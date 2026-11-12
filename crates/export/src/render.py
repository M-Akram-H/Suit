"""Run by Suit to render a deck for a website: manim-slides' render, saying how far it has
got, and then every slide's videos made ready to stream from a web server.

usage: python render.py DECK.py STAGING STOP

DECK.py is the deck exported for manim-slides, with a class called Deck. The videos and a
`manifest.json` describing them go to STAGING/videos and STAGING. Progress goes to the
standard output, one line each, starting with \\x1e:

    encoder NAME    what turns the pictures into video: software, nvenc, amf or qsv
    at SECONDS      the scene has been rendered up to this moment
    reverse N       the rewind video of the Nth slide is being made
    stream N        the Nth slide is being made ready to stream
    done

The videos are encoded by the graphics card where it can do that (NVIDIA, AMD or Intel),
and by the processor otherwise: `SUIT_ENCODER` says which, `auto` if it is not set. If a
graphics card's encoder fails in the middle of a render, the script ends with status 4,
and Suit runs it again with `SUIT_ENCODER=software`.

The render stops between two animations, so that no half-written video is left in
Manim's cache, once the file STOP exists or Suit, which started it, has gone. (Not a line
on the standard input: a thread waiting on it holds a lock that the processes manim-slides
starts to make the rewind videos then wait for for ever.)
"""

import hashlib
import importlib.util
import io
import json
import os
import pathlib
import shutil
import sys
import threading

REPLY = "\x1e"

# The status this ends with when a graphics card's encoder let the render down.
HARDWARE_FAILED = 4

# How much decoded video one part of a rewind holds: 200 MB, which is a second of full HD
# and a quarter of a second of 4K.
REWIND_MEMORY = 200 * 1024 * 1024

# How the colours of the videos are written down: the way Manim's pictures are turned
# into video (ITU-R BT.601, the narrow range). Manim leaves it unsaid, and a browser that
# is not told takes a full-HD video for BT.709, which shifts every colour a little.
COLOUR_SPACE = 5
COLOUR_RANGE = 1


class Stopped(Exception):
    """Suit asked for the render to stop."""


class Encoder:
    """One way of turning pictures into H.264 video: the processor's (libx264, which
    Manim uses) or a graphics card's."""

    def __init__(self, name, codec, options, pix_fmt="yuv420p", decoded="yuv420p", shared=None):
        self.name = name
        self.codec = codec
        self.options = options
        # What it is given Manim's pictures as: `rgba`, as they are, where a graphics
        # card turns the colours into video's itself, which the processor is slow at.
        self.pix_fmt = pix_fmt
        # What it is given the pictures of a video that was decoded as.
        self.decoded = decoded
        # A graphics card takes half a second to get ready to encode, and Manim makes a
        # video of every animation: so one encoder is opened and kept for all of them.
        # These are the options that make it give every picture back at once, so that
        # none is still inside it when the next video begins. `None` for the processor,
        # which opens an encoder in no time and does better looking ahead.
        self.shared = shared

    def told(self, rate):
        """The options for a video of `rate` pictures a second: a picture that stands
        alone every second, so that a browser can jump into the video anywhere and a
        rewind can be made a second at a time."""
        return {**self.options, **(self.shared or {}), "g": str(max(1, round(float(rate))))}

    def mark(self):
        """What videos made this way have in common. Videos with different marks cannot
        be joined into one."""
        said = [self.codec, sorted(self.options.items()), self.pix_fmt, self.shared is not None]
        return json.dumps(said)


def labelled(context):
    """Writes into the video how its colours are to be read."""
    try:
        context.colorspace = COLOUR_SPACE
        context.color_range = COLOUR_RANGE
    except Exception as error:  # an encoder that has no place for it
        print(f"suit: the video's colours are not labelled: {error}", file=sys.stderr)


# In the order they are tried. The quality asked of each is the one Manim gets from
# libx264 as it uses it (a constant rate factor of 23 at the medium preset), as near as
# each encoder has a word for it: measured on the sample deck for NVIDIA's and for the
# processor's quicker preset, where the pictures come out a little truer and the files a
# tenth to a fifth bigger; reckoned for the other two.
NVENC = {"preset": "p4", "tune": "hq", "rc": "vbr", "cq": "34", "b": "0", "profile": "high"}
NVENC_AT_ONCE = {"bf": "0", "delay": "0", "rc-lookahead": "0", "forced-idr": "1"}
AMF = {
    "usage": "transcoding",
    "quality": "balanced",
    "rc": "cqp",
    "qp_i": "24",
    "qp_p": "26",
    "qp_b": "28",
    "profile": "high",
}
AMF_AT_ONCE = {"bf": "0", "forced_idr": "1", "header_spacing": "1"}
QSV = {"preset": "medium", "global_quality": "25"}
QSV_AT_ONCE = {"bf": "0", "forced_idr": "1", "async_depth": "1", "look_ahead": "0"}
ENCODERS = [
    # NVIDIA. Given the pictures as they are first; as video's colours if a driver will
    # not have that.
    Encoder("nvenc", "h264_nvenc", NVENC, pix_fmt="rgba", shared=NVENC_AT_ONCE),
    Encoder("nvenc", "h264_nvenc", NVENC, shared=NVENC_AT_ONCE),
    # AMD, on Windows.
    Encoder("amf", "h264_amf", AMF, pix_fmt="rgba", shared=AMF_AT_ONCE),
    Encoder("amf", "h264_amf", AMF, pix_fmt="nv12", decoded="nv12", shared=AMF_AT_ONCE),
    # Intel.
    Encoder("qsv", "h264_qsv", QSV, pix_fmt="nv12", decoded="nv12", shared=QSV_AT_ONCE),
    # The processor: libx264 as Manim uses it, at a quicker preset.
    Encoder("software", "libx264", {"crf": "21", "preset": "veryfast"}),
]


def as_it_is(av, picture, format):
    """A picture of Manim's as a video frame. PyAV's usual way copies it byte by byte,
    which takes longer than encoding it; this way the frame is the picture itself."""
    try:
        return av.VideoFrame.from_numpy_buffer(picture, format=format)
    except Exception:  # a picture that is not laid out as one block of memory
        return av.VideoFrame.from_ndarray(picture, format=format)


def nal_units(data):
    """The units an H.264 packet is made of, as it comes from an encoder: each after a
    start code, three or four bytes long. Gives (kind, where it starts, where it ends),
    the start code included."""
    found, at = [], 0
    while True:
        at = data.find(b"\x00\x00\x01", at)
        if at < 0:
            break
        start = at - 1 if at > 0 and data[at - 1] == 0 else at
        if found:
            found[-1][2] = start
        kind = data[at + 3] & 0x1F if at + 3 < len(data) else 0
        found.append([kind, start, len(data)])
        at += 3
    return found


class Session:
    """One encoder for every video of a render that has pictures of one kind.

    The videos take turns in the order they were begun: Manim begins the next one while
    the last is still being encoded. A video's first picture is made one that stands
    alone, with the stream's headers in front of it, so that every file can be played
    by itself and they can be joined, as Manim joins the animations of a slide.
    """

    # The kinds of unit that are the stream's headers: its sequence and picture settings.
    HEADERS = (7, 8)

    def __init__(self, av, encoder, rate, width, height, pix_fmt):
        from fractions import Fraction

        self._av = av
        self.rate = rate
        self.size = (width, height)
        self.tick = Fraction(1, 1) / Fraction(rate)
        context = av.CodecContext.create(encoder.codec, "w")
        context.width, context.height, context.pix_fmt = width, height, pix_fmt
        context.framerate = rate
        context.time_base = self.tick
        context.options = encoder.told(rate)
        labelled(context)
        context.open()
        self.context = context
        self.count = 0
        self.headers = b""
        self._turn = threading.Condition()
        self._begun = 0
        self._now = 0

    def stream(self, container):
        with self._turn:
            number = self._begun
            self._begun += 1
        width, height = self.size
        inner = container.add_mux_stream("h264", rate=self.rate, width=width, height=height)
        inner.time_base = self.tick
        return Shared(self, number, inner)

    def wait_for(self, number):
        with self._turn:
            if not self._turn.wait_for(lambda: self._now == number, timeout=900):
                raise RuntimeError("a video waited a quarter of an hour for its turn to be encoded")

    def done(self, number):
        self.wait_for(number)
        with self._turn:
            self._now += 1
            self._turn.notify_all()

    def encode(self, frame, first):
        """The packet of one picture. Its times are counted over the whole session."""
        kinds = self._av.video.frame.PictureType
        frame.pts = self.count
        frame.time_base = self.tick
        frame.pict_type = kinds.I if first else kinds.NONE
        self.count += 1
        packets = list(self.context.encode(frame))
        if len(packets) != 1:
            # A picture kept back would come out into the next video.
            raise self._av.error.FFmpegError(
                22, f"the encoder gave {len(packets)} packets for one picture"
            )
        packet = packets[0]
        if not first:
            return packet
        data = bytes(packet)
        units = nal_units(data)
        ours = b"".join(data[a:b] for kind, a, b in units if kind in Session.HEADERS)
        if ours:
            self.headers = ours
            return packet
        if not self.headers:
            raise self._av.error.FFmpegError(22, "the encoder gives no stream headers")
        # An encoder that says its headers only once: every video gets them all the same.
        whole = self._av.Packet(self.headers + data)
        whole.pts, whole.dts, whole.time_base = packet.pts, packet.dts, packet.time_base
        whole.is_keyframe = True
        return whole

    def close(self):
        try:
            for _ in self.context.encode(None):
                pass
        except Exception:
            pass


class Shared:
    """One video's part of a [`Session`], which Manim and the rewinds use as they would a
    video stream of PyAV's: `encode(frame)` gives the packets to write, and `encode()` at
    the end says that the video has all its pictures."""

    def __init__(self, session, number, inner):
        object.__setattr__(self, "_session", session)
        object.__setattr__(self, "_number", number)
        object.__setattr__(self, "_inner", inner)
        object.__setattr__(self, "_start", None)

    def __getattr__(self, name):
        return getattr(self._inner, name)

    def __setattr__(self, name, value):
        # Manim says the size and the pixel format it wants; the session has its own.
        if name not in ("pix_fmt", "width", "height"):
            setattr(self._inner, name, value)

    def encode(self, frame=None):
        session = self._session
        if frame is None:
            session.done(self._number)
            return []
        session.wait_for(self._number)
        first = self._start is None
        if first:
            object.__setattr__(self, "_start", session.count)
        packet = session.encode(frame, first)
        packet.pts -= self._start
        packet.dts -= self._start
        packet.stream = self._inner
        return [packet]


class Encoded:
    """A video stream of PyAV's with an encoder of its own. Manim says which pixel format
    it wants; the encoder's is the one that is set."""

    def __init__(self, stream, pix_fmt):
        object.__setattr__(self, "_stream", stream)
        object.__setattr__(self, "_pix_fmt", pix_fmt)

    def __getattr__(self, name):
        return getattr(self._stream, name)

    def __setattr__(self, name, value):
        setattr(self._stream, name, self._pix_fmt if name == "pix_fmt" else value)


class Maker:
    """How the videos of this render are encoded."""

    def __init__(self, av, encoder, rate, width, height):
        self._av = av
        self.encoder = encoder
        self.rate = rate
        self.size = (width, height)
        self._sessions = {}
        self._opening = threading.Lock()

    def stream(self, container, decoded=False, rate=None, size=None, options=None):
        """A stream of `container` to encode pictures into: Manim's own, or with
        `decoded` those of a video that was decoded. `options` are what Manim would
        have told its own encoder."""
        encoder, av = self.encoder, self._av
        rate, size = rate or self.rate, size or self.size
        pix_fmt = encoder.decoded if decoded else encoder.pix_fmt
        if encoder.shared is not None and (rate, size) == (self.rate, self.size):
            with self._opening:
                if decoded not in self._sessions:
                    self._sessions[decoded] = Session(av, encoder, rate, *size, pix_fmt)
            return self._sessions[decoded].stream(container)
        if encoder.shared is not None:
            # A video of another size than the deck's, such as a file of the author's
            # that is to be rewound: the processor does that one.
            encoder = ENCODERS[-1]
            pix_fmt = encoder.decoded if decoded else encoder.pix_fmt
        # Manim's own options but the quality, which every encoder has its own word for.
        told = {key: value for key, value in (options or {}).items() if key != "crf"}
        told.update(encoder.told(rate))
        stream = container.add_stream(encoder.codec, rate=rate, options=told)
        stream.pix_fmt = pix_fmt
        stream.width, stream.height = size
        labelled(stream.codec_context)
        return Encoded(stream, pix_fmt)

    def close(self):
        for session in self._sessions.values():
            session.close()

    def works(self):
        """Whether this computer really encodes that way: two short videos of the
        slides' size are made as the slides will be, read back, and looked at."""
        import numpy

        av = self._av
        width, height = self.size
        colour = (88, 196, 221)
        picture = numpy.zeros((height, width, 4), numpy.uint8)
        picture[..., 3] = 255
        picture[:, : width // 2, :3] = colour
        try:
            for pictures in (3, 2):
                file = io.BytesIO()
                with av.open(file, "w", format="mp4") as made:
                    stream = self.stream(made)
                    for _ in range(pictures):
                        for packet in stream.encode(as_it_is(av, picture.copy(), "rgba")):
                            made.mux(packet)
                    for packet in stream.encode():
                        made.mux(packet)
                file.seek(0)
                with av.open(file) as given:
                    seen = [frame.to_ndarray(format="rgb24") for frame in given.decode(video=0)]
                if len(seen) != pictures or seen[-1].shape[:2] != (height, width):
                    raise ValueError(f"{len(seen)} pictures came back of {pictures}")
                left = seen[-1][height // 2, width // 4].astype(int)
                right = seen[-1][height // 2, 3 * width // 4].astype(int)
                if abs(left - colour).max() >= 16 or right.max() >= 16:
                    raise ValueError(f"the colours came back wrong: {left} and {right}")
            return True
        except Exception as error:  # whatever a driver that is not there has to say
            encoder = self.encoder
            print(
                f"suit: {encoder.codec} given {encoder.pix_fmt} does not work here: {error}",
                file=sys.stderr,
            )
            self.close()
            return False


def choose(av, wanted, rate, width, height):
    """What to encode with: the encoder asked for by name, or with `auto` the first
    graphics card that works; the processor if none does."""
    for encoder in ENCODERS[:-1]:
        named = wanted in ("auto", encoder.name, f"{encoder.name}:{encoder.pix_fmt}")
        if named and wanted != "software":
            maker = Maker(av, encoder, rate, width, height)
            if maker.works():
                return maker
    return Maker(av, ENCODERS[-1], rate, width, height)


class ManimsAv:
    """Stands where Manim's file writer has the `av` module, and is that module, except
    that a video Manim opens to encode with libx264 is encoded by `maker`, and that its
    pictures are handed over without being copied."""

    def __init__(self, av, maker):
        self._av = av
        self._maker = maker
        self.VideoFrame = Frames(av)

    def __getattr__(self, name):
        return getattr(self._av, name)

    def open(self, *args, **kwargs):
        container = self._av.open(*args, **kwargs)
        writing = kwargs.get("mode", args[1] if len(args) > 1 else "r") == "w"
        return Written(container, self._maker) if writing else container


class Frames:
    """Stands where Manim's file writer has `av.VideoFrame`."""

    def __init__(self, av):
        self._av = av

    def __getattr__(self, name):
        return getattr(self._av.VideoFrame, name)

    def from_ndarray(self, picture, format="rgb24"):
        return as_it_is(self._av, picture, format)


class Written:
    """A video file being written by Manim."""

    def __init__(self, container, maker):
        self._container = container
        self._maker = maker

    def __getattr__(self, name):
        return getattr(self._container, name)

    def __enter__(self):
        self._container.__enter__()
        return self

    def __exit__(self, *problem):
        return self._container.__exit__(*problem)

    def add_stream(self, codec_name=None, rate=None, options=None, **more):
        if codec_name != "libx264":
            return self._container.add_stream(codec_name, rate=rate, options=options, **more)
        return self._maker.stream(self._container, rate=rate, options=options)


def turn_round(source, target, maker, check):
    """Writes the video `source` to `target` with its pictures in the opposite order.

    The video is taken apart at its pictures that stand alone: the stretch from one to the
    next can be decoded by itself. The stretches are decoded last one first, each turned
    round and encoded, so no more than one stretch of pictures is held at a time. A
    stretch too long for that is decoded several times over, a part of it kept each time.
    """
    import av
    from fractions import Fraction

    with av.open(str(source)) as given:
        inner = given.streams.video[0]
        described = inner.codec_context
        rate = inner.average_rate or inner.base_rate
        width, height = described.width, described.height
        stretches = []
        for packet in given.demux(inner):
            if packet.dts is None:
                continue
            if packet.is_keyframe or not stretches:
                stretches.append([])
            stretches[-1].append(packet)

        at_once = max(1, REWIND_MEMORY // max(1, width * height * 3 // 2))
        if any(len(stretch) > 16 * at_once for stretch in stretches):
            raise ValueError("the video has too few pictures that stand alone")

        def pictures(stretch, first, last):
            """The pictures of the stretch from the `first` up to the `last`, in order."""
            decoder = av.CodecContext.create(described.name, "r")
            decoder.extradata = described.extradata
            # On several of the processor's cores at once.
            decoder.thread_type = "AUTO"
            kept, number = [], 0
            for packet in [*stretch, None]:
                for frame in decoder.decode(packet):
                    if first <= number < last:
                        kept.append(frame)
                    number += 1
            return kept

        def turned_round():
            for stretch in reversed(stretches):
                last = len(stretch)
                while last > 0:
                    first = max(0, last - at_once)
                    yield from reversed(pictures(stretch, first, last))
                    last = first

        # The next pictures are decoded while these are encoded.
        ahead = Ahead(turned_round(), at_once)
        try:
            with av.open(str(target), "w") as made:
                outer = maker.stream(made, decoded=True, rate=rate, size=(width, height))
                tick = Fraction(1, 1) / Fraction(rate)
                for number, frame in enumerate(ahead):
                    if number % 30 == 0:
                        check()
                    frame.pts = number
                    frame.time_base = tick
                    # Whatever kind of picture it was in the video it came from.
                    frame.pict_type = av.video.frame.PictureType.NONE
                    for packet in outer.encode(frame):
                        made.mux(packet)
                for packet in outer.encode():
                    made.mux(packet)
        finally:
            ahead.close()


class Ahead:
    """Runs through `items` on a thread of its own, up to `room` of them ahead of whoever
    takes them."""

    END = object()

    def __init__(self, items, room):
        import queue

        self._queue = queue.Queue(maxsize=room)
        self._closed = threading.Event()
        self._thread = threading.Thread(target=self._run, args=(items,), daemon=True)
        self._thread.start()

    def _put(self, item):
        import queue

        while not self._closed.is_set():
            try:
                self._queue.put(item, timeout=0.1)
                return True
            except queue.Full:
                pass
        return False

    def _run(self, items):
        try:
            for item in items:
                if not self._put(item):
                    return
            self._put(Ahead.END)
        except BaseException as error:
            self._put(error)

    def __iter__(self):
        while True:
            item = self._queue.get()
            if item is Ahead.END:
                return
            if isinstance(item, BaseException):
                raise item
            yield item

    def close(self):
        self._closed.set()
        self._thread.join()


def main():
    deck_file = pathlib.Path(sys.argv[1]).resolve()
    staging = pathlib.Path(sys.argv[2]).resolve()
    stop = pathlib.Path(sys.argv[3]).resolve()
    suit = os.getppid()

    # Whatever Manim prints goes where errors go; the standard output is for Suit.
    replies = sys.stdout
    sys.stdout = sys.stderr

    def say(*words):
        replies.write(REPLY + " ".join(str(word) for word in words) + "\n")
        replies.flush()

    def check():
        if stop.exists() or os.getppid() != suit:
            raise Stopped

    import av
    from manim import config
    import manim.scene.scene_file_writer as file_writer
    import manim_slides.slide.base as base

    spec = importlib.util.spec_from_file_location("deck", deck_file)
    module = importlib.util.module_from_spec(spec)
    # The deck sets its own size, frame rate and background as it is read.
    spec.loader.exec_module(module)
    config.progress_bar = "none"
    config.verbosity = "WARNING"

    rate = file_writer.to_av_frame_rate(config.frame_rate)
    wanted = os.environ.get("SUIT_ENCODER", "auto").strip().lower() or "auto"
    maker = choose(av, wanted, rate, config.pixel_width, config.pixel_height)
    encoder = maker.encoder
    say("encoder", encoder.name)
    # What an earlier render left was perhaps encoded another way, and videos encoded in
    # different ways cannot be joined into one slide: then all of it is made again.
    mark = pathlib.Path("encoded-with")
    if not mark.exists() or mark.read_text() != encoder.mark():
        shutil.rmtree(pathlib.Path("media") / "videos", ignore_errors=True)
        shutil.rmtree("slides", ignore_errors=True)
        mark.write_text(encoder.mark())
    file_writer.av = ManimsAv(av, maker)
    # Manim draws the next animation while the last ones are still being encoded.
    config.max_inflight_encoders = 3
    # The thread that encodes hands each picture to the encoder and then waits to be let
    # back into Python, which the thread that draws gives up only every so often: five
    # thousandths of a second as Python comes, longer than encoding the picture takes.
    sys.setswitchinterval(float(os.environ.get("SUIT_SWITCH", "0.0005")))

    deck = module.Deck
    play = deck.play

    def watched(self, *args, **kwargs):
        # Between two animations, never in the middle of one.
        check()
        play(self, *args, **kwargs)
        say("at", f"{self.renderer.time:.6f}")

    deck.play = watched

    # The rewind videos are made on threads of their own while Manim goes on to the next
    # slide, a few at a time. manim-slides is given an empty file to be going on with.
    from concurrent.futures import ThreadPoolExecutor

    reverse = base.reverse_video_file
    # One at a time through a graphics card's encoder, which is quick; two at a time on
    # the processor.
    rewinding = ThreadPoolExecutor(max_workers=1 if encoder.shared else 2)
    rewinds = []
    said = threading.Lock()
    rewound = 0

    def rewind(source, target):
        nonlocal rewound
        turn_round(source, target, maker, check)
        with said:
            rewound += 1
            say("reverse", rewound)

    def reversing(source, target, **how):
        check()
        pathlib.Path(target).touch()
        rewinds.append((rewinding.submit(rewind, source, target), source, target, how))

    base.reverse_video_file = reversing

    def unfinished():
        """Takes away the rewind videos that are not whole, so that the next export does
        not take one for finished."""
        rewinding.shutdown(wait=True, cancel_futures=True)
        for made, _, target, _ in rewinds:
            if made.cancelled() or made.exception() is not None:
                pathlib.Path(target).unlink(missing_ok=True)

    try:
        scene = deck()
        scene.render()
        for made, source, target, how in rewinds:
            try:
                made.result()
            except ValueError as error:
                # A video Suit cannot take apart, such as a file of the author's with one
                # picture that stands alone: manim-slides' own way, which is slower.
                print(f"suit: rewinding {source} the slow way: {error}", file=sys.stderr)
                pathlib.Path(target).unlink(missing_ok=True)
                reverse(source, target, **how)
                rewound += 1
                say("reverse", rewound)
        rewinding.shutdown()
        maker.close()
    except av.error.FFmpegError:
        unfinished()
        if encoder.name == "software":
            raise
        import traceback

        traceback.print_exc()
        print(f"suit: {encoder.codec} failed; the render is done without it", file=sys.stderr)
        sys.stderr.flush()
        # Not sys.exit: an encoder's thread may still be waiting, and would keep Python alive.
        os._exit(HARDWARE_FAILED)
    except BaseException:
        unfinished()
        raise

    presentation = json.loads((pathlib.Path("slides") / "Deck.json").read_text())
    videos = staging / "videos"
    videos.mkdir(parents=True, exist_ok=True)

    def named(number, source, ending):
        """A name that changes with what is in the file, so that browsers and web servers
        may keep a copy for good: the next export of a changed slide has another name."""
        digest = hashlib.sha256(source.read_bytes()).hexdigest()[:10]
        return f"{number:02d}-{digest}{ending}{source.suffix.lower()}"

    def stream_ready(source, target):
        """Copies the video with its index at the front, so that a browser can start
        playing before it has the whole file."""
        with av.open(str(source)) as given:
            with av.open(str(target), "w", options={"movflags": "faststart"}) as made:
                inner = given.streams.video[0]
                outer = made.add_stream_from_template(inner)
                for packet in given.demux(inner):
                    if packet.dts is None:
                        continue
                    packet.stream = outer
                    made.mux(packet)

    def place(number, source, ending):
        target = videos / named(number, source, ending)
        if source.suffix.lower() == ".mp4":
            stream_ready(source, target)
        else:
            # A slide that shows a file of the author's: it goes as it is.
            shutil.copyfile(source, target)
        return f"videos/{target.name}"

    slides = []
    for number, slide in enumerate(presentation["slides"], start=1):
        check()
        say("stream", number)
        # Named from the folder the render ran in.
        forwards = pathlib.Path(slide["file"]).resolve()
        backwards = pathlib.Path(slide["rev_file"]).resolve()
        video = place(number, forwards, "")
        back = video if backwards == forwards else place(number, backwards, "-back")
        is_video = forwards.suffix.lower() in (".mp4", ".mov", ".webm", ".m4v")
        slides.append(
            {
                "kind": "video" if is_video else "image",
                "video": video,
                "back": back,
                "loop": slide.get("loop", False),
                "auto_next": slide.get("auto_next", False),
                "playback_rate": slide.get("playback_rate", 1.0),
                "reversed_playback_rate": slide.get("reversed_playback_rate", 1.0),
                "notes": slide.get("notes", ""),
            }
        )

    manifest = {
        "resolution": presentation.get("resolution"),
        "background": presentation.get("background_color"),
        "slides": slides,
    }
    (staging / "manifest.json").write_text(json.dumps(manifest, indent=1))
    say("done")


if __name__ == "__main__":
    try:
        main()
    except Stopped:
        print("stopped", file=sys.stderr)
        sys.exit(3)
