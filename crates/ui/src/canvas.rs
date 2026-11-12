//! Drawing a snapshot of the scene: Manim's outlines, rasterised the way Cairo would.

use std::{
    collections::HashMap,
    panic::{AssertUnwindSafe, catch_unwind},
    path::PathBuf,
    sync::{Arc, LazyLock, Mutex},
};

use eframe::egui;
use suit_core::{DeckConfig, Rgba, VarId};
use suit_render::{Drawn, Outline, Picture};
use tiny_skia::{
    BlendMode, Color, FillRule, FilterQuality, LineCap, LineJoin, Paint, PathBuilder, PathSegment,
    PathStroker, Pixmap, PixmapMut, PixmapPaint, Stroke, Transform,
};

/// Manim's frame is eight scene units high whatever the resolution.
const FRAME_HEIGHT: f32 = 8.0;
/// Manim's stroke widths are hundredths of a scene unit.
const STROKE_UNIT: f32 = 0.01;
/// Points further from the middle than this, in scene units, are drawn as if they were
/// this far: the frame is eight units high, and the rasteriser counts in sixteen bits.
const FAR: f32 = 100.0;

/// The visible part of the scene, centred on the origin, in scene units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub width: f32,
    pub height: f32,
}

impl Frame {
    pub fn of(config: &DeckConfig) -> Frame {
        let aspect = config.width as f32 / config.height as f32;
        Frame {
            width: FRAME_HEIGHT * aspect,
            height: FRAME_HEIGHT,
        }
    }

    pub fn aspect(self) -> f32 {
        self.width / self.height
    }

    /// Scene point to a position inside `rect`. Scene `y` points up, screen `y` down.
    pub fn to_screen(self, rect: egui::Rect, [x, y]: [f32; 2]) -> egui::Pos2 {
        let scale = rect.height() / self.height;
        rect.center() + egui::vec2(x * scale, -y * scale)
    }

    /// The inverse of [`Frame::to_screen`].
    pub fn to_scene(self, rect: egui::Rect, pos: egui::Pos2) -> [f32; 2] {
        let scale = rect.height() / self.height;
        let offset = pos - rect.center();
        [offset.x / scale, -offset.y / scale]
    }

    /// The largest rectangle of the frame's shape that fits in `available`, centred.
    pub fn fit(self, available: egui::Rect) -> egui::Rect {
        let size = match available.width() / available.height() > self.aspect() {
            true => egui::vec2(available.height() * self.aspect(), available.height()),
            false => egui::vec2(available.width(), available.width() / self.aspect()),
        };
        egui::Rect::from_center_size(available.center(), size)
    }
}

/// A picture smaller than this many pixels is painted by one of the processor's cores:
/// sharing it out would take longer than painting it.
const WORTH_SHARING: u32 = 320 * 180;
/// A strip of the picture is at least this many rows high.
const LEAST_STRIP: usize = 4;
/// Rows a strip is painted beyond its own, above and below, and that are thrown away.
/// A curve that leaves the surface is cut where it leaves, only roughly: the cut must
/// not be where the strip's own rows are.
const MARGIN: usize = 3;

/// How many of the processor's cores paint a picture of this size: all of them, up to
/// eight, each a strip of the picture from edge to edge.
fn cores_for(width: u32, height: u32) -> usize {
    static CORES: LazyLock<usize> = LazyLock::new(|| {
        let cores = std::thread::available_parallelism().map_or(1, |cores| cores.get());
        cores.clamp(1, 8)
    });
    match width.saturating_mul(height) < WORTH_SHARING {
        true => 1,
        false => *CORES,
    }
}

/// One outline made ready to paint: what does not depend on the strip it is painted
/// into is worked out once.
struct Ready<'d> {
    drawn: &'d Drawn,
    /// From the scene to the pixels of the whole picture.
    to_pixels: Transform,
    /// Its outline, in straight pieces (see [`straightened`]).
    path: Option<tiny_skia::Path>,
    /// The outline of its stroke, likewise, where the stroke is wide enough to be
    /// painted as a shape of its own. A hair's width is painted as a line, strip by strip.
    stroke: Option<tiny_skia::Path>,
    /// The rows of the picture it can touch: the first, and the one after the last.
    rows: (usize, usize),
    /// About how wide it is, in pixels.
    width: f32,
}

/// A stroke at least this many pixels wide is a shape. tiny-skia paints one up to a
/// pixel wide as a line of varying strength, in its own way.
const A_SHAPE_FROM: f32 = 1.5;

/// How far, in pixels, the straight pieces a curve is painted as may be from the curve.
const FINE: f32 = 0.05;

/// The path with every curve as a run of straight pieces, none further than `fine` from
/// its curve. tiny-skia paints straight edges exactly. A curve it follows only roughly,
/// up to a quarter of a pixel off, and differently when the curve leaves the surface:
/// then the strips of a picture would not fit together, and a circle standing still
/// would shimmer as the strips change from frame to frame.
fn straightened(path: &tiny_skia::Path, fine: f32) -> Option<tiny_skia::Path> {
    use tiny_skia::Point;
    // Wang's bound: how many pieces keep a curve of this degree within `fine`, given
    // the largest second difference of its control points.
    let pieces = |bend: f32, degree: f32| {
        let pieces = (degree * (degree - 1.0) / 8.0 * bend / fine).sqrt().ceil();
        // Not a number where a point is not; one piece is then as good as any.
        (pieces as usize).clamp(1, 1024)
    };
    let second =
        |a: Point, b: Point, c: Point| (a.x - 2.0 * b.x + c.x).hypot(a.y - 2.0 * b.y + c.y);
    let mut builder = PathBuilder::new();
    let mut at = Point::zero();
    for segment in path.segments() {
        match segment {
            PathSegment::MoveTo(to) => {
                builder.move_to(to.x, to.y);
                at = to;
            }
            PathSegment::LineTo(to) => {
                builder.line_to(to.x, to.y);
                at = to;
            }
            PathSegment::QuadTo(control, to) => {
                let count = pieces(second(at, control, to), 2.0);
                for piece in 1..count {
                    let t = piece as f32 / count as f32;
                    let s = 1.0 - t;
                    builder.line_to(
                        s * s * at.x + 2.0 * s * t * control.x + t * t * to.x,
                        s * s * at.y + 2.0 * s * t * control.y + t * t * to.y,
                    );
                }
                builder.line_to(to.x, to.y);
                at = to;
            }
            PathSegment::CubicTo(first, second_control, to) => {
                let bend = second(at, first, second_control).max(second(first, second_control, to));
                let count = pieces(bend, 3.0);
                for piece in 1..count {
                    let t = piece as f32 / count as f32;
                    let s = 1.0 - t;
                    let (a, b, c, d) = (s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t);
                    builder.line_to(
                        a * at.x + b * first.x + c * second_control.x + d * to.x,
                        a * at.y + b * first.y + c * second_control.y + d * to.y,
                    );
                }
                builder.line_to(to.x, to.y);
                at = to;
            }
            PathSegment::Close => builder.close(),
        }
    }
    builder.finish()
}

impl<'d> Ready<'d> {
    fn new(drawn: &'d Drawn, to_pixels: Transform, height: u32) -> Ready<'d> {
        let curved = match drawn.picture {
            Some(_) => None,
            None => path(&drawn.paths),
        };
        let scale = to_pixels
            .sx
            .abs()
            .max(to_pixels.sy.abs())
            .max(f32::MIN_POSITIVE);
        let fine = FINE / scale;
        let stroke_pixels = drawn.stroke_width * STROKE_UNIT * scale;
        let stroked = drawn.stroke_width > 0.0 && drawn.stroke[3] > 0.0;
        // The stroke goes round the curves as they are, and is straightened afterwards.
        let stroke = curved
            .as_ref()
            .filter(|_| stroked && stroke_pixels >= A_SHAPE_FROM)
            .and_then(|path| {
                let scale = PathStroker::compute_resolution_scale(&to_pixels);
                path.stroke(&stroke_of(drawn), scale)
            })
            .and_then(|outline| straightened(&outline, fine));
        let path = curved.and_then(|path| straightened(&path, fine));

        // Where it is, in scene units: what it is made of, and for a picture its corners.
        let (mut low, mut high) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
        let mut include = |[x, y]: [f32; 2]| {
            low = [low[0].min(x), low[1].min(y)];
            high = [high[0].max(x), high[1].max(y)];
        };
        match (&drawn.picture, stroke.as_ref().or(path.as_ref())) {
            (Some(picture), _) => {
                let [a, b, c] = picture.corners;
                let d = [b[0] + c[0] - a[0], b[1] + c[1] - a[1]];
                [a, b, c, d].into_iter().for_each(&mut include);
            }
            (None, Some(outline)) => {
                let bounds = outline.bounds();
                include([bounds.left(), bounds.top()]);
                include([bounds.right(), bounds.bottom()]);
            }
            (None, None) => {}
        }
        // A corner of a stroke that is painted as a line reaches as far as ten times
        // its width; and a pixel either way for the smoothing of the edges.
        let reach = match (&stroke, stroked) {
            (None, true) => 10.0 * stroke_pixels + 2.0,
            _ => 2.0,
        };
        let row = |y: f32| to_pixels.sy * y + to_pixels.ty;
        let (top, bottom) = (row(low[1]).min(row(high[1])), row(low[1]).max(row(high[1])));
        let limit = |row: f32| row.clamp(0.0, height as f32) as usize;
        let rows = match top.is_finite() && bottom.is_finite() {
            true => (limit((top - reach).floor()), limit((bottom + reach).ceil())),
            false => (0, 0),
        };
        Ready {
            drawn,
            to_pixels,
            path,
            stroke,
            rows,
            width: ((high[0] - low[0]) * scale).clamp(0.0, 16384.0),
        }
    }

    /// About what one row of it costs to paint, in the time it takes to paint a hundred
    /// pixels of plain background.
    fn weight(&self) -> f32 {
        let edges = match (&self.stroke, self.drawn.picture.is_some()) {
            (_, true) => 0.0,
            (Some(_), _) => 2.0,
            (None, _) => 1.0,
        };
        edges * 12.0 + self.width * 0.02
    }
}

/// Where the picture is cut into strips that take about as long to paint as each other:
/// the row each strip begins at, and the row after the last. A slide's shapes are seldom
/// spread evenly from top to bottom; two lines of text are two narrow bands of work.
fn cut(ready: &[Ready], width: u32, height: u32, strips: usize) -> Vec<usize> {
    let height = height as usize;
    let strips = strips.min(height / LEAST_STRIP).max(1);
    if strips == 1 {
        return vec![0, height];
    }
    // What each row costs: clearing it and handing it on, and every shape on it. Kept
    // as what changes from one row to the next, and summed up below.
    let mut change = vec![0.0f32; height + 1];
    for shape in ready {
        let (top, bottom) = shape.rows;
        if top < bottom {
            change[top] += shape.weight();
            change[bottom] -= shape.weight();
        }
    }
    let plain = width as f32 * 0.01;
    let mut cost = Vec::with_capacity(height);
    let (mut now, mut total) = (0.0f32, 0.0f32);
    for step in &change[..height] {
        now += step;
        total += plain + now.max(0.0);
        cost.push(total);
    }
    let mut cuts = vec![0];
    for strip in 1..strips {
        let share = total * strip as f32 / strips as f32;
        let at = cost.partition_point(|&so_far| so_far < share);
        let last = *cuts.last().expect("it starts with one");
        if at >= last + LEAST_STRIP && at + LEAST_STRIP <= height {
            cuts.push(at);
        }
    }
    cuts.push(height);
    cuts
}

/// Paints rows of the picture: the rows of `into`, which begin at row `top`. `spare` is
/// where a strip that is not the whole picture is painted first, with a margin.
fn paint_strip(
    into: &mut [u8],
    spare: &mut Vec<u8>,
    (width, height): (u32, u32),
    top: usize,
    background: Rgba,
    ready: &[Ready],
) {
    let row = width as usize * 4;
    let rows = into.len() / row;
    let whole = top == 0 && rows == height as usize;
    // The rows painted: the strip's own and, where there is more picture, the margin.
    let first = match whole {
        true => 0,
        false => top.saturating_sub(MARGIN),
    };
    let after = match whole {
        true => rows,
        false => (top + rows + MARGIN).min(height as usize),
    };
    let surface = match whole {
        true => &mut *into,
        false => {
            spare.resize((after - first) * row, 0);
            spare.as_mut_slice()
        }
    };
    let Some(mut strip) = PixmapMut::from_bytes(surface, width, (after - first) as u32) else {
        return;
    };
    let [r, g, b, _] = background.0;
    strip.fill(Color::from_rgba8(r, g, b, 255));
    for shape in ready {
        if shape.rows.1 <= first || shape.rows.0 >= after {
            continue;
        }
        let to_strip = shape.to_pixels.post_translate(0.0, -(first as f32));
        // A shape the rasteriser gives up on is one shape missing from the picture.
        // It must never be the end of the window, and of what was not saved in it.
        let painted = catch_unwind(AssertUnwindSafe(|| draw(&mut strip, shape, to_strip)));
        if painted.is_err() {
            eprintln!("suit: a shape could not be drawn and was left out");
        }
    }
    if !whole {
        let from = (top - first) * row;
        into.copy_from_slice(&spare[from..from + rows * row]);
    }
}

/// A surface to paint frames on, kept between frames so that playing a slide does not
/// allocate a full-screen buffer sixty times a second.
#[derive(Default)]
pub struct Raster {
    pixmap: Option<Pixmap>,
    /// Where each core paints its strip before the strip's own rows go into the picture.
    spare: Vec<Vec<u8>>,
    /// How many cores paint, if not as many as there are: for the tests.
    cores: Option<usize>,
}

impl Raster {
    /// Paints `drawn`, back to front, on `background` into an image of `size` pixels.
    /// `moved` shifts the outlines of one object, in scene units: an object being dragged,
    /// before Manim has been asked where everything ends up.
    pub fn draw<'d>(
        &mut self,
        drawn: impl IntoIterator<Item = &'d Drawn>,
        frame: Frame,
        background: Rgba,
        size: [u32; 2],
        moved: Option<(VarId, [f32; 2])>,
    ) -> egui::ColorImage {
        let [width, height] = size.map(|side| side.max(1));
        let fits = |pixmap: &Pixmap| pixmap.width() == width && pixmap.height() == height;
        let pixmap = match self.pixmap.take().filter(fits) {
            Some(pixmap) => self.pixmap.insert(pixmap),
            None => self
                .pixmap
                .insert(Pixmap::new(width, height).expect("the size is not zero")),
        };
        let scale = height as f32 / frame.height;
        let to_pixels = Transform::from_scale(scale, -scale)
            .post_translate(width as f32 / 2.0, height as f32 / 2.0);
        let ready: Vec<Ready> = drawn
            .into_iter()
            .map(|drawn| {
                let owned = |(var, _): &(VarId, [f32; 2])| {
                    drawn.owners.iter().any(|(owner, _)| owner == var)
                };
                let transform = match moved.filter(owned) {
                    Some((_, [dx, dy])) => to_pixels.pre_translate(dx, dy),
                    None => to_pixels,
                };
                Ready::new(drawn, transform, height)
            })
            .collect();

        // The picture is painted in strips from edge to edge, each by a core of its own.
        let cores = self.cores.unwrap_or_else(|| cores_for(width, height));
        let cuts = cut(&ready, width, height, cores);
        let strips = cuts.len() - 1;
        if self.spare.len() < strips {
            self.spare.resize_with(strips, Vec::new);
        }
        let (ready, size, row) = (&ready, (width, height), width as usize * 4);
        let mut rest = pixmap.data_mut();
        let mut spares = self.spare.iter_mut();
        std::thread::scope(|scope| {
            for (index, bounds) in cuts.windows(2).enumerate() {
                let (top, after) = (bounds[0], bounds[1]);
                let (rows, below) = rest.split_at_mut((after - top) * row);
                rest = below;
                let spare = spares.next().expect("one for every strip");
                let mut paint = move || paint_strip(rows, spare, size, top, background, ready);
                // The last strip is painted here: this thread would only wait otherwise.
                match index + 1 == strips {
                    true => paint(),
                    false => drop(scope.spawn(paint)),
                }
            }
        });
        egui::ColorImage::from_rgba_premultiplied([width as usize, height as usize], pixmap.data())
    }
}

/// Paints one picture on a surface of its own; see [`Raster::draw`].
pub fn rasterize<'d>(
    drawn: impl IntoIterator<Item = &'d Drawn>,
    frame: Frame,
    background: Rgba,
    size: [u32; 2],
    moved: Option<(VarId, [f32; 2])>,
) -> egui::ColorImage {
    Raster::default().draw(drawn, frame, background, size, moved)
}

/// The pixels of `picture`, decoded once and kept: a slide that plays shows the same few
/// pictures in every frame. `None` if they are not a picture after all.
fn pixels(picture: &Picture) -> Option<Arc<Pixmap>> {
    type Decoded = HashMap<PathBuf, Option<Arc<Pixmap>>>;
    static KEPT: LazyLock<Mutex<Decoded>> = LazyLock::new(Mutex::default);
    let mut kept = KEPT.lock().ok()?;
    if let Some(known) = kept.get(&picture.file) {
        return known.clone();
    }
    // Nothing clever: a deck has a handful of pictures, and when it has had many, the
    // ones still in use are decoded again.
    if kept.len() >= 64 {
        kept.clear();
    }
    let decoded = Pixmap::decode_png(&picture.png).ok().map(Arc::new);
    kept.insert(picture.file.clone(), decoded.clone());
    decoded
}

/// Paints a picture where Manim has it: any parallelogram, given by three of its corners.
fn draw_picture(pixmap: &mut PixmapMut, picture: &Picture, to_pixels: Transform) {
    let Some(source) = pixels(picture) else {
        return;
    };
    let [top_left, top_right, bottom_left] = picture.corners;
    let (width, height) = (source.width() as f32, source.height() as f32);
    // From the picture's own pixels to the scene: one pixel right is a step along the top
    // edge, one pixel down a step along the left edge.
    let place = Transform::from_row(
        (top_right[0] - top_left[0]) / width,
        (top_right[1] - top_left[1]) / width,
        (bottom_left[0] - top_left[0]) / height,
        (bottom_left[1] - top_left[1]) / height,
        top_left[0],
        top_left[1],
    );
    let paint = PixmapPaint {
        opacity: picture.opacity.clamp(0.0, 1.0),
        blend_mode: BlendMode::SourceOver,
        quality: FilterQuality::Bilinear,
    };
    let source = source.as_ref().as_ref();
    pixmap.draw_pixmap(0, 0, source, &paint, place.post_concat(to_pixels), None);
}

fn draw(pixmap: &mut PixmapMut, shape: &Ready, to_pixels: Transform) {
    let drawn = shape.drawn;
    if let Some(picture) = &drawn.picture {
        draw_picture(pixmap, picture, to_pixels);
        return;
    }
    let Some(path) = &shape.path else {
        return;
    };
    // Fill first, stroke on top: the order Manim's Cairo camera uses.
    if let Some(paint) = paint(drawn.fill) {
        pixmap.fill_path(path, &paint, FillRule::Winding, to_pixels, None);
    }
    if drawn.stroke_width > 0.0
        && let Some(paint) = paint(drawn.stroke)
    {
        match &shape.stroke {
            // What tiny-skia does with a stroke that is a shape, done once for all strips.
            Some(outline) => pixmap.fill_path(outline, &paint, FillRule::Winding, to_pixels, None),
            None => pixmap.stroke_path(path, &paint, &stroke_of(drawn), to_pixels, None),
        }
    }
}

/// Cairo's defaults, which Manim leaves alone unless a joint or cap style is set.
fn stroke_of(drawn: &Drawn) -> Stroke {
    Stroke {
        width: drawn.stroke_width * STROKE_UNIT,
        miter_limit: 10.0,
        line_cap: LineCap::Butt,
        line_join: LineJoin::Miter,
        dash: None,
    }
}

fn paint(rgba: [f32; 4]) -> Option<Paint<'static>> {
    let [r, g, b, a] = rgba.map(|channel| channel.clamp(0.0, 1.0));
    if a <= 0.0 {
        return None;
    }
    let mut paint = Paint::default();
    paint.set_color(Color::from_rgba(r, g, b, a)?);
    paint.anti_alias = true;
    Some(paint)
}

fn path(outlines: &[Outline]) -> Option<tiny_skia::Path> {
    let mut builder = PathBuilder::new();
    for outline in outlines {
        // Manim draws nothing of an outline with a point that is not a number.
        let numbers = |point: &[f32; 2]| point[0].is_finite() && point[1].is_finite();
        if !outline.points.iter().all(numbers) {
            continue;
        }
        // A graph near a pole has points astronomically far away. What can be seen of a
        // stroke that leaves the picture is the same wherever beyond its edge it ends.
        let near = |[x, y]: [f32; 2]| [x.clamp(-FAR, FAR), y.clamp(-FAR, FAR)];
        let Some((&start, curves)) = outline.points.split_first() else {
            continue;
        };
        let [x, y] = near(start);
        builder.move_to(x, y);
        for &[first, second, end] in curves.as_chunks::<3>().0 {
            let ([x1, y1], [x2, y2], [x, y]) = (near(first), near(second), near(end));
            builder.cubic_to(x1, y1, x2, y2, x, y);
        }
        if outline.closed {
            builder.close();
        }
    }
    builder.finish()
}

/// A texture that is repainted only when what it shows changes.
#[derive(Default)]
pub struct Cached<K> {
    key: Option<K>,
    texture: Option<egui::TextureHandle>,
}

impl<K: PartialEq> Cached<K> {
    pub fn get(
        &mut self,
        ctx: &egui::Context,
        name: &str,
        key: K,
        paint: impl FnOnce() -> egui::ColorImage,
    ) -> egui::TextureId {
        if self.key.as_ref() != Some(&key) || self.texture.is_none() {
            self.texture = Some(ctx.load_texture(name, paint(), egui::TextureOptions::LINEAR));
            self.key = Some(key);
        }
        self.texture.as_ref().expect("just set").id()
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use suit_render::{Drawn, Outline};

    use super::*;

    /// The graph of 1/x, joined up across its pole the way Manim joins it, reaches a
    /// million million units up and down. That used to end the program.
    #[test]
    fn points_far_outside_the_picture_or_not_numbers_at_all_do_no_harm() {
        let stroke = |points: Vec<[f32; 2]>| Drawn {
            owners: Vec::new(),
            paths: vec![Outline {
                points,
                closed: false,
            }],
            fill: [0.0; 4],
            stroke: [1.0; 4],
            stroke_width: 4.0,
            picture: None,
        };
        let huge = 1.0e15;
        let line = |from: [f32; 2], to: [f32; 2]| vec![from, from, to, to];
        let drawn = [
            stroke(line([-0.05, -20.0], [0.0, -huge])),
            stroke(line([0.0, -huge], [0.0, huge])),
            stroke(line([0.0, huge], [0.05, 20.0])),
            stroke(line([1.0, f32::NAN], [2.0, 1.0])),
            stroke(line([f32::INFINITY, 0.0], [2.0, 1.0])),
            stroke(line([-3.0, 2.0], [3.0, 2.0])),
        ];
        let frame = Frame {
            width: 8.0 * 16.0 / 9.0,
            height: 8.0,
        };
        let image = rasterize(&drawn, frame, Rgba::BLACK, [640, 360], None);
        let lit = |x: usize, y: usize| image.pixels[y * 640 + x].r() > 128;
        // The stroke through the pole runs down the middle of the picture, top to bottom.
        assert!(lit(320, 20) && lit(320, 340));
        // The ordinary line is where it belongs: two units up, three to either side.
        assert!(lit(320 - 100, 180 - 90) && lit(320 + 100, 180 - 90));
        assert!(!lit(100, 300));
    }

    /// Forty letter-sized closed shapes of thirty curves each: a slide with two lines of
    /// text, with outlines `stroke_width` wide.
    fn two_lines_of_text(stroke_width: f32) -> Vec<Drawn> {
        let shape = |index: usize| {
            let (cx, cy) = (
                -6.0 + (index % 20) as f32 * 0.6,
                1.0 - (index / 20) as f32 * 1.2,
            );
            let mut points = vec![[cx + 0.25, cy]];
            for curve in 1..=30 {
                let angle = |part: f32| (curve as f32 - 1.0 + part) / 30.0 * std::f32::consts::TAU;
                let at = |a: f32, r: f32| [cx + r * a.cos(), cy + r * a.sin()];
                points.extend([
                    at(angle(0.33), 0.27),
                    at(angle(0.66), 0.23),
                    at(angle(1.0), 0.25),
                ]);
            }
            let outline = Outline {
                points,
                closed: true,
            };
            Drawn {
                owners: Vec::new(),
                paths: vec![outline],
                fill: [1.0; 4],
                stroke: [0.3, 0.8, 0.9, 1.0],
                stroke_width,
                picture: None,
            }
        };
        (0..40).map(shape).collect()
    }

    const WIDESCREEN: Frame = Frame {
        width: 8.0 * 16.0 / 9.0,
        height: 8.0,
    };

    /// How far apart two pictures are: the most a colour of a pixel differs by, and how
    /// many pixels differ by more than two levels.
    fn apart(one: &egui::ColorImage, other: &egui::ColorImage) -> (u16, usize) {
        assert_eq!(one.size, other.size);
        let level = |a: &egui::Color32, b: &egui::Color32| {
            let part = |a: u8, b: u8| (i16::from(a) - i16::from(b)).unsigned_abs();
            part(a.r(), b.r())
                .max(part(a.g(), b.g()))
                .max(part(a.b(), b.b()))
        };
        let levels = one
            .pixels
            .iter()
            .zip(&other.pixels)
            .map(|(a, b)| level(a, b));
        (
            levels.clone().max().unwrap_or(0),
            levels.filter(|&level| level > 2).count(),
        )
    }

    #[test]
    fn strips_painted_by_several_cores_make_the_picture_one_core_makes() {
        // Text with outlines, with hair-thin ones; a ring as high as the picture, half
        // see-through over the text, which every strip has a part of.
        let mut drawn = two_lines_of_text(4.0);
        drawn.extend(two_lines_of_text(0.5).into_iter().map(|mut letter| {
            for point in &mut letter.paths[0].points {
                point[1] -= 2.5;
            }
            letter
        }));
        let ring = |r: f32| {
            let k = 0.552_284_8 * r;
            let points = vec![
                [r, 0.0],
                [r, k],
                [k, r],
                [0.0, r],
                [-k, r],
                [-r, k],
                [-r, 0.0],
                [-r, -k],
                [-k, -r],
                [0.0, -r],
                [k, -r],
                [r, -k],
                [r, 0.0],
            ];
            Outline {
                points,
                closed: true,
            }
        };
        drawn.push(Drawn {
            owners: Vec::new(),
            paths: vec![ring(3.9), ring(2.0)],
            fill: [0.9, 0.2, 0.3, 0.5],
            stroke: [1.0, 1.0, 0.2, 0.8],
            stroke_width: 6.0,
            picture: None,
        });
        for size in [[1920, 1080], [1280, 720], [641, 487]] {
            let paint = |cores: usize| {
                let mut raster = Raster {
                    cores: Some(cores),
                    ..Raster::default()
                };
                raster.draw(&drawn, WIDESCREEN, Rgba::BLACK, size, None)
            };
            let alone = paint(1);
            for cores in [2, 5, 8] {
                let (most, many) = apart(&alone, &paint(cores));
                // The pictures are the same but for a pixel here and there: an edge
                // that leaves a strip is cut off where it leaves, and what is left of it
                // is a few hundredths of a pixel from where the whole edge was.
                assert!(
                    most <= 20 && many <= 16,
                    "{cores} cores at {size:?}: a pixel is {most} levels off, {many} by more than 2"
                );
            }
        }
    }

    #[test]
    fn the_strips_share_the_work_not_the_rows() {
        // Two lines of text in the upper half of the picture: nearly all strips are there.
        let drawn = two_lines_of_text(4.0);
        let scale = 1080.0 / 8.0;
        let to_pixels = Transform::from_scale(scale, -scale).post_translate(960.0, 540.0);
        let ready: Vec<Ready> = drawn
            .iter()
            .map(|drawn| Ready::new(drawn, to_pixels, 1080))
            .collect();
        let cuts = cut(&ready, 1920, 1080, 8);
        assert_eq!((cuts[0], cuts[cuts.len() - 1]), (0, 1080));
        assert!(cuts.windows(2).all(|pair| pair[1] >= pair[0] + LEAST_STRIP));
        // The letters are between rows 360 and 610.
        let among = cuts
            .iter()
            .filter(|&&row| (330..640).contains(&row))
            .count();
        assert!(among >= 5, "{cuts:?}");
        // With nothing on it, the picture is cut evenly, to the row.
        let even = cut(&[], 1920, 1080, 4);
        assert_eq!(even.len(), 5);
        for (cut, even) in even.iter().zip([0usize, 270, 540, 810, 1080]) {
            assert!(cut.abs_diff(even) <= 1, "{cut} is not near {even}");
        }
        assert_eq!(cut(&[], 1920, 6, 4), vec![0, 6]);
    }

    /// Not a check, a measurement: `cargo test -p suit-ui full_hd -- --ignored --nocapture`
    #[test]
    #[ignore = "a timing, not a test"]
    fn full_hd_frame_time() {
        let drawn = two_lines_of_text(4.0);
        let frame = WIDESCREEN;
        // Where the time goes, at full HD.
        let (width, height) = (1920u32, 1080u32);
        let scale = height as f32 / frame.height;
        let to_pixels = Transform::from_scale(scale, -scale)
            .post_translate(width as f32 / 2.0, height as f32 / 2.0);
        let timed = |what: &str, work: &mut dyn FnMut()| {
            let started = Instant::now();
            for _ in 0..10 {
                work();
            }
            println!(
                "  {what}: {:.2} ms",
                started.elapsed().as_secs_f64() * 100.0
            );
        };
        let mut pixmap = Pixmap::new(width, height).unwrap();
        timed("new pixmap + clear", &mut || {
            let mut fresh = Pixmap::new(width, height).unwrap();
            fresh.fill(Color::from_rgba8(0, 0, 0, 255));
        });
        timed("build paths", &mut || {
            for drawn in &drawn {
                std::hint::black_box(path(&drawn.paths));
            }
        });
        let paths: Vec<tiny_skia::Path> = drawn.iter().filter_map(|d| path(&d.paths)).collect();
        let white = paint([1.0; 4]).unwrap();
        timed("fill 40 shapes", &mut || {
            for path in &paths {
                pixmap.fill_path(path, &white, FillRule::Winding, to_pixels, None);
            }
        });
        let stroke = Stroke {
            width: 0.04,
            miter_limit: 10.0,
            line_cap: LineCap::Butt,
            line_join: LineJoin::Miter,
            dash: None,
        };
        timed("stroke 40 shapes", &mut || {
            for path in &paths {
                pixmap.stroke_path(path, &white, &stroke, to_pixels, None);
            }
        });
        timed("to egui image", &mut || {
            std::hint::black_box(egui::ColorImage::from_rgba_premultiplied(
                [width as usize, height as usize],
                pixmap.data(),
            ));
        });
        for size in [[960, 540], [1920, 1080], [2560, 1440], [3840, 2160]] {
            for cores in [Some(1), None] {
                let mut raster = Raster {
                    cores,
                    ..Raster::default()
                };
                let started = Instant::now();
                for _ in 0..20 {
                    raster.draw(&drawn, frame, Rgba::BLACK, size, None);
                }
                println!(
                    "{}x{}, {}: {:.1} ms per frame",
                    size[0],
                    size[1],
                    match cores {
                        Some(_) => "one core".to_owned(),
                        None => format!("{} cores", cores_for(size[0], size[1])),
                    },
                    started.elapsed().as_secs_f64() * 50.0
                );
            }
        }
    }
}
