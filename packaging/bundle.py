#!/usr/bin/env python3
"""What Suit's installers bring with them besides Suit: a Python of Suit's own, Manim and
everything it needs installed into it, and on Windows, on a Mac and in the AppImage a LaTeX
(TinyTeX) for formulas.

    python3 packaging/bundle.py windows OUT    puts OUT/python and OUT/TinyTeX together,
                                               for the Windows setup (build-windows.sh)
    python3 packaging/bundle.py linux-python   fetches the Python the Fedora package and
                                               the AppImage are built with, and says where
                                               it is
    python3 packaging/bundle.py linux-latex OUT
                                               puts TinyTeX for Linux into OUT/TinyTeX,
                                               for the AppImage (build-appimage.sh)
    python3 packaging/bundle.py appimage-runtime
                                               fetches the program an AppImage starts
                                               with, and says where it is
    python3 packaging/bundle.py text-sources   fetches the sources of the libraries the
                                               AppImage lays text out with, and says where
                                               they are, one on a line
    python3 packaging/bundle.py native-libraries PYTHON-FOLDER LICENCES
                                               copies the libraries pycairo and ManimPango
                                               use into PYTHON-FOLDER/lib/native, and their
                                               licences into LICENCES, for the AppImage
                                               (build-appimage.sh)
    python3 packaging/bundle.py macos-python   fetches the Python of Suit for Macs, and
                                               says where it is
    python3 packaging/bundle.py macos-latex OUT
                                               puts TinyTeX for Macs into OUT/TinyTeX
    python3 packaging/bundle.py cairo-sources  fetches the sources of Cairo and what it
                                               needs, compiled for pycairo on a Mac, and
                                               says where they are, one on a line
    python3 packaging/bundle.py macos-tools    makes a Python environment with the tools
                                               the Mac build uses, and says where its
                                               commands are
    PYTHON packaging/bundle.py finish PYTHON-FOLDER
                                               takes out of a Python with Manim installed
                                               what Manim does not use, and compiles the
                                               rest; run with that Python (build-rpm.sh,
                                               build-appimage.sh, build-macos.sh)

Everything is downloaded once into target/bundle/downloads and checked against the
checksums written below, or, for the few LaTeX packages added to TinyTeX, against TeX
Live's own list of them. Nothing is installed on this computer: the Windows Python's
packages are unpacked from the wheels made for Windows, without running it.

Needs Python 3.10 or newer and an internet connection the first time. For the Windows
bundle it makes a Python environment of its own in target/bundle/tools, with pip and
py7zr, which reads the 7-Zip archive TinyTeX for Windows comes in.
"""

import hashlib
import io
import lzma
import os
import shutil
import subprocess
import sys
import tarfile
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WORK = ROOT / "target" / "bundle"
DOWNLOADS = WORK / "downloads"

# The Python: a build of CPython that can be put anywhere and runs there
# (https://github.com/astral-sh/python-build-standalone). 3.12, which the versions of
# Manim and manim-slides Suit is written against are known to install on.
PYTHON_RELEASE = "20261110"
PYTHON_VERSION = "3.12.16"
PYTHONS = {
    "windows": (
        "x86_64-pc-windows-msvc",
        "355ee61b8207b91574491b1c6dc9b0ebb4408fc56bfafe498f3ef439314b52dc",
    ),
    "linux": (
        "x86_64-unknown-linux-gnu",
        "6a9e62dad033790aef722dbd370e0ce76ce17b73627ba3ae679f537049350b39",
    ),
    "macos": (
        "aarch64-apple-darwin",
        "2f11b8aa3726bdbd87dd9eb76568412faddf4f47e26913fa45d6a2e424972acd",
    ),
}

# TinyTeX (https://yihui.org/tinytex/): TeX Live, small. Its first edition has LaTeX and
# the fonts and packages most documents use; Manim also needs the four below.
TINYTEX = "v2026.11"
TINYTEX_WINDOWS_SHA256 = "375e8adec0177cd9ec6a1f8c76efe0c22b1a0c260e76a00386bcea52d88e5354"
TINYTEX_LINUX_SHA256 = "5b75befa848deae702ae6fa12ff0eef3f110d7e4e2a979ae99f101eba3c9c70d"
TINYTEX_MACOS_SHA256 = "9416a257c4caea2f82351fa2f89252b8bd75dceeb0ce6e442d25530b1922a02d"
# Mirrors of TeX Live, tried in turn. The last one passes each file on to a mirror nearby,
# and now and then that is one whose certificate is not in order, or one a day behind.
CTAN = [
    "https://mirrors.mit.edu/CTAN/systems/texlive/tlnet",
    "https://ctan.math.illinois.edu/systems/texlive/tlnet",
    "https://mirror.ctan.org/systems/texlive/tlnet",
]
# What Manim's formulas use that TinyTeX's first edition does not have: the document
# class, the package it is cut out with, English for babel, and what turns the result
# into shapes. Each with whether it is macros (found under texmf-dist) or programs.
LATEX_PACKAGES = [
    ("standalone", "macros"),
    ("preview", "macros"),
    ("babel-english", "macros"),
    ("dvisvgm", "macros"),
]
# dvisvgm's program, for each system TinyTeX is put together for.
LATEX_PROGRAMS = {
    "windows": "dvisvgm.windows",
    "linux": "dvisvgm.x86_64-linux",
    "macos": "dvisvgm.universal-darwin",
}

# The program an AppImage starts with, which mounts the files after it and runs AppRun
# (https://github.com/AppImage/type2-runtime): a release of it, and its checksum as
# GitHub gives it.
APPIMAGE_RUNTIME = "20251108"
APPIMAGE_RUNTIME_SHA256 = "2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d"

# The libraries Pango lays text out with, and Pango itself, compiled for the AppImage
# (appimage/build-text.sh), in the order they are built: AlmaLinux 8's own Pango is older
# than the one Manim asks for (1.44, which places letters exactly), and its Fontconfig
# cannot read the font settings of today's distributions (Fontconfig reads older settings,
# not newer ones, so it is the newest). Pango 1.50 is the newest that
# works with AlmaLinux 8's Cairo. Each with its checksum as its makers publish it, or as
# GitHub gives it.
TEXT_LIBRARIES = [
    (
        "https://github.com/fribidi/fribidi/releases/download/v1.0.18/fribidi-1.0.18.tar.xz",
        "1de5e8073d035388b71d0b2d452b1da1f8caeea8a7702997b401fe1b6250727f",
    ),
    (
        "https://download.gnome.org/sources/glib/2.84/glib-2.84.4.tar.xz",
        "8a9ea10943c36fc117e253f80c91e477b673525ae45762942858aef57631bb90",
    ),
    (
        "https://github.com/harfbuzz/harfbuzz/releases/download/15.2.0/harfbuzz-15.2.0.tar.xz",
        "e2ec49090744383cdbe7df808c1cedaafba06a97be8dc4211fe546ba585f12cb",
    ),
    (
        "https://gitlab.freedesktop.org/api/v4/projects/890/packages/generic/fontconfig/"
        "2.18.4/fontconfig-2.18.4.tar.xz",
        "95013637eff5f81d4871dd16cd098c273264c16d0f9f0b27cc43b81b2794bee3",
    ),
    (
        "https://download.gnome.org/sources/pango/1.50/pango-1.50.14.tar.xz",
        "1d67f205bfc318c27a29cfdfb6828568df566795df0cb51d2189cde7f2d581e8",
    ),
]

# Cairo, which pycairo draws with, and what it needs, compiled for Macs
# (macos/build-cairo.sh), in the order they are built: pycairo has no ready-made wheel for
# Macs, and the Cairo of Homebrew would bring a dozen libraries more, made for the newest
# macOS only. libpng is compiled rather than taken from Cairo's own recipe, which names an
# older one. Each with its checksum as its makers publish it.
CAIRO_LIBRARIES = [
    (
        "https://cairographics.org/releases/pixman-0.46.4.tar.xz",
        "a098c33924754ad43f981b740f6d576c70f9ed1006e12221b1845431ebce1239",
    ),
    (
        "https://download.sourceforge.net/libpng/libpng-1.6.59.tar.xz",
        "d80dd2a38a37f803cb9b6ac7b14bd6e74ddc3b654780a8380bdf93523fdb4389",
    ),
    (
        "https://cairographics.org/releases/cairo-1.18.6.tar.xz",
        "1c767308174337a74694da0f3ec069c271452163a1ef4540964c50c301f157d4",
    ),
]

# py7zr, which reads 7-Zip archives, for TinyTeX's Windows download.
TOOLS = ["py7zr==1.0.0"]
# What the Mac build uses: Meson and Ninja compile Cairo; delocate puts the libraries
# pycairo uses into its wheel; dmgbuild makes the disk image.
MACOS_TOOLS = ["meson==1.12.1", "ninja==1.13.2", "delocate==0.13.0", "dmgbuild==2.0.0"]

# What the packages need on Windows besides what they need on Linux, which pip, unpacking
# for another system, cannot see: the colours of the command line.
WINDOWS_EXTRA = ["colorama==0.4.6"]


def say(*words):
    # What it does goes to the error stream: the commands that say where something is
    # print that alone, for the build scripts to read.
    print("bundle:", *words, file=sys.stderr, flush=True)


def sha256(path):
    digest = hashlib.sha256()
    with open(path, "rb") as file:
        for block in iter(lambda: file.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def fetch(url, name, check):
    """Downloads `url` into the downloads folder as `name`, unless it is there already, and
    returns its path. `check(path)` says whether the file is the one wanted."""
    path = DOWNLOADS / name
    path.parent.mkdir(parents=True, exist_ok=True)
    if path.is_file() and check(path):
        return path
    say("downloading", url)
    partial = path.with_suffix(path.suffix + ".part")
    request = urllib.request.Request(url, headers={"User-Agent": "suit-packaging"})
    with urllib.request.urlopen(request, timeout=600) as answer, open(partial, "wb") as out:
        shutil.copyfileobj(answer, out)
    if not check(partial):
        partial.unlink()
        sys.exit(f"bundle: {url} is not what was expected; nothing was used")
    partial.replace(path)
    return path


def pinned(digest):
    return lambda path: sha256(path) == digest


def python_download(system):
    triple, digest = PYTHONS[system]
    name = f"cpython-{PYTHON_VERSION}+{PYTHON_RELEASE}-{triple}-install_only_stripped.tar.gz"
    url = (
        "https://github.com/astral-sh/python-build-standalone/releases/download/"
        f"{PYTHON_RELEASE}/{name.replace('+', '%2B')}"
    )
    return fetch(url, name, pinned(digest))


def requirements():
    """Every package of the environment Suit's tests pass in, pinned: docker/constraints.txt."""
    lines = (ROOT / "docker" / "constraints.txt").read_text().splitlines()
    return [line.strip() for line in lines if line.strip() and not line.startswith("#")]


def tools(name="tools", packages=TOOLS):
    """The Python environment with what this script needs beyond Python itself."""
    venv = WORK / name
    python = venv / ("Scripts/python.exe" if os.name == "nt" else "bin/python")
    wanted, made = "\n".join(packages), venv / "wanted.txt"
    if not python.is_file() or not made.is_file() or made.read_text() != wanted:
        say("making", venv)
        shutil.rmtree(venv, ignore_errors=True)
        subprocess.run([sys.executable, "-m", "venv", str(venv)], check=True)
        subprocess.run([str(python), "-m", "pip", "install", "-q", *packages], check=True)
        made.write_text(wanted)
    return python


# ── Windows ──────────────────────────────────────────────────────────────────


def windows_wheels(pip_python):
    """Downloads every package for Windows and Python 3.12 into wheels-windows. A package
    that has no wheel there is pure Python, and a wheel is made of it here."""
    wheels = WORK / "wheels-windows"
    wheels.mkdir(parents=True, exist_ok=True)
    wanted = requirements() + WINDOWS_EXTRA
    for package in wanted:
        name, version = package.split("==")
        known = name.lower().replace("-", "_").replace(".", "_")
        if any(
            wheel.name.lower().replace("-", "_").startswith(f"{known}_{version}")
            or wheel.name.lower().startswith(f"{known}-{version}")
            for wheel in wheels.iterdir()
        ):
            continue
        download = [
            str(pip_python), "-m", "pip", "download", "-q", "--no-deps",
            "--only-binary=:all:", "--platform", "win_amd64",
            "--python-version", "3.12", "--implementation", "cp",
            "--abi", "cp312", "--abi", "abi3", "--abi", "none",
            "-d", str(wheels), package,
        ]  # fmt: skip
        if subprocess.run(download).returncode == 0:
            continue
        say(package, "has no wheel for Windows; making one of its source")
        made = subprocess.run(
            [str(pip_python), "-m", "pip", "wheel", "-q", "--no-deps", "-w", str(wheels), package]
        )
        if made.returncode != 0 or not any(
            wheel.name.lower().startswith(known) and wheel.name.endswith("-none-any.whl")
            for wheel in wheels.iterdir()
        ):
            sys.exit(f"bundle: {package} is neither to be had for Windows nor pure Python")
    return wheels, wanted


def windows_python(out, pip_python):
    """Puts the Windows Python, with Manim installed into it, into out/python."""
    target = out / "python"
    shutil.rmtree(target, ignore_errors=True)
    with tarfile.open(python_download("windows")) as archive:
        archive.extractall(out, filter="data")
    # What Manim does not use: windows with Tk, and the Python editor written in it.
    for unused in ["tcl", "Lib/tkinter", "Lib/idlelib", "Lib/turtledemo", "Lib/test"]:
        shutil.rmtree(target / unused, ignore_errors=True)
    for unused in ["DLLs/_tkinter.pyd", "DLLs/tcl86t.dll", "DLLs/tk86t.dll", "Lib/turtle.py"]:
        (target / unused).unlink(missing_ok=True)

    wheels, wanted = windows_wheels(pip_python)
    site = target / "Lib" / "site-packages"
    say("installing Manim into the Windows Python")
    subprocess.run(
        [
            str(pip_python), "-m", "pip", "install", "-q", "--no-index", "--no-deps",
            "--find-links", str(wheels), "--only-binary=:all:", "--platform", "win_amd64",
            "--python-version", "3.12", "--implementation", "cp", "--abi", "cp312",
            "--abi", "abi3", "--abi", "none", "--upgrade", "--target", str(site), *wanted,
        ],
        check=True,
    )  # fmt: skip
    # The commands pip writes for the packages are made for this computer, not Windows.
    shutil.rmtree(site / "bin", ignore_errors=True)
    without_tests(site)


def without_tests(site):
    """Takes away the packages' own tests, which nothing imports: 60 MB of them."""
    for tests in sorted(site.rglob("tests"), reverse=True):
        if tests.is_dir() and (tests.parent / "__init__.py").is_file():
            shutil.rmtree(tests)


def ls_r(tree):
    """Writes the list of files kpathsea looks things up in (what mktexlsr writes)."""
    lines = ["% ls-R -- filename database for kpathsea; do not change this line."]
    for folder, folders, files in os.walk(tree):
        folders.sort()
        relative = Path(folder).relative_to(tree).as_posix()
        lines += ["", "./:" if relative == "." else f"./{relative}:"]
        lines += sorted(folders + [name for name in files if name != "ls-R"])
    (Path(tree) / "ls-R").write_text("\n".join(lines) + "\n", newline="\n")


def latex_packages(system):
    """The LaTeX packages to add for `system`, downloaded, each checked against TeX
    Live's list."""
    for mirror in CTAN:
        try:
            return latex_packages_from(mirror, system)
        except (OSError, SystemExit) as problem:
            say(f"{mirror} did not do: {problem}")
            # Another mirror may have another day's packages, and so another list.
            (DOWNLOADS / "ctan" / "texlive.tlpdb.xz").unlink(missing_ok=True)
    sys.exit("bundle: none of the mirrors of TeX Live had the LaTeX packages")


def latex_packages_from(mirror, system):
    """The same, from one mirror."""
    database = fetch(f"{mirror}/tlpkg/texlive.tlpdb.xz", "ctan/texlive.tlpdb.xz", lambda _: True)
    listed = lzma.decompress(database.read_bytes()).decode("utf-8", "replace")
    checksums = {}
    name = None
    for line in listed.splitlines():
        if line.startswith("name "):
            name = line[5:]
        elif line.startswith("containerchecksum ") and name:
            checksums[name] = line.split()[1]
    found = []
    for package, kind in LATEX_PACKAGES + [(LATEX_PROGRAMS[system], "programs")]:
        if package not in checksums:
            sys.exit(f"bundle: TeX Live has no package {package}")
        digest = checksums[package]

        def matches(path, digest=digest):
            return hashlib.sha512(path.read_bytes()).hexdigest() == digest

        path = fetch(f"{mirror}/archive/{package}.tar.xz", f"ctan/{package}.tar.xz", matches)
        found.append((path, kind))
    return found


def windows_latex(out, tool_python):
    """Puts TinyTeX for Windows, with what Manim needs added, into out/TinyTeX."""
    target = out / "TinyTeX"
    shutil.rmtree(target, ignore_errors=True)
    exe = fetch(
        f"https://github.com/rstudio/tinytex-releases/releases/download/{TINYTEX}/"
        f"TinyTeX-1-windows-{TINYTEX}.exe",
        f"TinyTeX-1-windows-{TINYTEX}.exe",
        pinned(TINYTEX_WINDOWS_SHA256),
    )
    say("unpacking TinyTeX for Windows")
    # A program that unpacks the 7-Zip archive that follows it: the archive is read from
    # where its signature is.
    unpack = (
        "import io, sys, py7zr\n"
        "data = open(sys.argv[1], 'rb').read()\n"
        "at = data.find(b'7z\\xbc\\xaf\\x27\\x1c')\n"
        "with py7zr.SevenZipFile(io.BytesIO(data[at:])) as archive:\n"
        "    archive.extractall(sys.argv[2])\n"
    )
    subprocess.run([str(tool_python), "-I", "-c", unpack, str(exe), str(out)], check=True)
    if not (target / "bin" / "windows" / "latex.exe").is_file():
        sys.exit("bundle: TinyTeX for Windows is not laid out as expected")
    add_latex_packages(target, "windows")


def add_latex_packages(target, system):
    """Adds what Manim needs besides to the TinyTeX in `target`."""
    for archive_path, kind in latex_packages(system):
        with tarfile.open(archive_path) as archive:
            for member in archive.getmembers():
                # What a package of macros has in tlpkg describes it, and goes to the
                # top; the rest is relative to texmf-dist.
                inside = kind == "macros" and not member.name.startswith("tlpkg/")
                archive.extract(member, target / "texmf-dist" if inside else target, filter="data")
    # Ghostscript, which dvisvgm needs only for PostScript, which Manim does not write.
    shutil.rmtree(target / "tlpkg" / "tlgs", ignore_errors=True)
    ls_r(target / "texmf-dist")


def linux_latex(out):
    """Puts TinyTeX for Linux, with what Manim needs added, into out/TinyTeX."""
    out = Path(out).resolve()
    out.mkdir(parents=True, exist_ok=True)
    target = out / "TinyTeX"
    shutil.rmtree(target, ignore_errors=True)
    archive_path = fetch(
        f"https://github.com/rstudio/tinytex-releases/releases/download/{TINYTEX}/"
        f"TinyTeX-1-linux-x86_64-{TINYTEX}.tar.xz",
        f"TinyTeX-1-linux-x86_64-{TINYTEX}.tar.xz",
        pinned(TINYTEX_LINUX_SHA256),
    )
    say("unpacking TinyTeX for Linux")
    with tarfile.open(archive_path) as archive:
        archive.extractall(out, filter="data")
    (out / ".TinyTeX").rename(target)
    if not (target / "bin" / "x86_64-linux" / "latex").exists():
        sys.exit("bundle: TinyTeX for Linux is not laid out as expected")
    add_latex_packages(target, "linux")
    size = sum(path.stat().st_size for path in target.rglob("*") if path.is_file())
    say(f"TinyTeX: {size / 1e6:.0f} MB")


def macos_latex(out):
    """Puts TinyTeX for Macs, with what Manim needs added, into out/TinyTeX."""
    out = Path(out).resolve()
    out.mkdir(parents=True, exist_ok=True)
    target = out / "TinyTeX"
    shutil.rmtree(target, ignore_errors=True)
    archive_path = fetch(
        f"https://github.com/rstudio/tinytex-releases/releases/download/{TINYTEX}/"
        f"TinyTeX-1-darwin-{TINYTEX}.tar.xz",
        f"TinyTeX-1-darwin-{TINYTEX}.tar.xz",
        pinned(TINYTEX_MACOS_SHA256),
    )
    say("unpacking TinyTeX for Macs")
    with tarfile.open(archive_path) as archive:
        archive.extractall(out, filter="data")
    if not (target / "bin" / "universal-darwin" / "latex").exists():
        sys.exit("bundle: TinyTeX for Macs is not laid out as expected")
    add_latex_packages(target, "macos")
    size = sum(path.stat().st_size for path in target.rglob("*") if path.is_file())
    say(f"TinyTeX: {size / 1e6:.0f} MB")


def text_sources():
    return [fetch(url, url.rsplit("/", 1)[1], pinned(digest)) for url, digest in TEXT_LIBRARIES]


def cairo_sources():
    return [fetch(url, url.rsplit("/", 1)[1], pinned(digest)) for url, digest in CAIRO_LIBRARIES]


def appimage_runtime():
    return fetch(
        f"https://github.com/AppImage/type2-runtime/releases/download/{APPIMAGE_RUNTIME}/"
        "runtime-x86_64",
        f"appimage-runtime-{APPIMAGE_RUNTIME}-x86_64",
        pinned(APPIMAGE_RUNTIME_SHA256),
    )


# What every Linux has as part of its C library, and which a program has to take from the
# system it runs on, together with the C library itself.
C_LIBRARY = (
    "ld-linux",
    "libc.so",
    "libm.so",
    "libdl.so",
    "libpthread.so",
    "librt.so",
    "libresolv.so",
    "libutil.so",
    "libgcc_s.so",
    "libstdc++.so",
)


def native_libraries(folder, licences):
    """Copies the libraries the compiled parts of pycairo and ManimPango use, and the ones
    those use in turn, into folder/lib/native as they are: all but the C library's own,
    from where they are found (LD_LIBRARY_PATH first). Suit has the Python it starts look
    there first (`Sidecar::command`), so that Manim draws on a Linux that has none of
    them, or other versions. The licence of each goes into `licences`: from the AlmaLinux
    package it came with, or, for one build-text.sh compiled, from what that kept of its
    source.

    auditwheel, which puts such libraries inside the wheels instead, renames them and
    rewrites the modules to match; the tool it does that with breaks ManimPango's."""
    folder = Path(folder).resolve()
    licences = Path(licences).resolve()
    site = next(folder.glob("lib/python3.*/site-packages"))
    modules = [*site.glob("cairo/*.so"), *site.glob("manimpango/*.so")]
    if not modules:
        sys.exit("bundle: pycairo and ManimPango are not installed in this Python")
    listed = subprocess.run(
        ["ldd", *map(str, modules)], capture_output=True, text=True, check=True
    ).stdout
    native = folder / "lib" / "native"
    shutil.rmtree(native, ignore_errors=True)
    native.mkdir(parents=True)
    packages, built = set(), set()
    for line in listed.splitlines():
        if "=>" not in line:
            continue
        name, found = (part.strip() for part in line.split("=>", 1))
        path = found.split(" (")[0].strip()
        if not path.startswith("/"):
            sys.exit(f"bundle: {name} is used but not found: {line.strip()}")
        if name.startswith(C_LIBRARY) or (native / name).exists():
            continue
        shutil.copyfile(path, native / name)
        if path.startswith(("/usr/", "/lib")):
            package = subprocess.run(
                ["rpm", "-qf", "--queryformat", "%{NAME}", os.path.realpath(path)],
                capture_output=True, text=True, check=True,
            ).stdout
            packages.add(package)
        else:
            built.add(Path(path).resolve().parent.parent / "share" / "licenses")
    copied = list(native.iterdir())
    size = sum(path.stat().st_size for path in copied)
    say(f"{len(copied)} libraries for Cairo and Pango: {size / 1e6:.0f} MB")

    # Each package's licences: those it marks as such, and those among its documents (or
    # its -common package's), where some keep theirs.
    def files(*query):
        found = subprocess.run(["rpm", *query], capture_output=True, text=True).stdout
        return [Path(line) for line in found.splitlines() if line.startswith("/")]

    for package in sorted(packages):
        documents = files("-qd", package, f"{package}-common")
        named = [path for path in documents if path.name.startswith(("COPYING", "LICENSE", "LICENCE"))]
        kept = Path("/usr/share/licenses", package)
        extra = list(kept.iterdir()) if kept.is_dir() else []
        found = {path for path in [*files("-qL", package), *named, *extra] if path.is_file()}
        if not found:
            sys.exit(f"bundle: no licence found for {package}")
        (licences / package).mkdir(parents=True, exist_ok=True)
        for path in found:
            shutil.copyfile(path, licences / package / path.name)
    for kept in built:
        shutil.copytree(kept, licences, dirs_exist_ok=True)


def windows(out):
    out = Path(out).resolve()
    out.mkdir(parents=True, exist_ok=True)
    tool_python = tools()
    windows_python(out, tool_python)
    windows_latex(out, tool_python)
    for part in ["python", "TinyTeX"]:
        size = sum(path.stat().st_size for path in (out / part).rglob("*") if path.is_file())
        say(f"{part}: {size / 1e6:.0f} MB")


def finish(folder):
    """What a Python with Manim does not need goes, and the rest is compiled, so that
    Python finds it ready where it cannot write: in /usr, or in Suit.app, whose signature
    a change would break. Run with that Python."""
    folder = Path(folder).resolve()
    if Path(sys.executable).resolve().parent.parent != folder:
        sys.exit("bundle: finish is to be run with the Python in the folder it finishes")
    library = folder / "lib" / f"python{sys.version_info[0]}.{sys.version_info[1]}"
    for unused in ["tkinter", "idlelib", "turtledemo", "test"]:
        path = library / unused
        if path.is_dir():
            shutil.rmtree(path)
    for path in (library / "lib-dynload").glob("_tkinter.*"):
        path.unlink()
    for pattern in ["tcl*", "tk*", "itcl*", "thread*", "libtcl*", "libtk*"]:
        for path in (folder / "lib").glob(pattern):
            shutil.rmtree(path) if path.is_dir() else path.unlink()
    without_tests(library / "site-packages")
    # The commands pip made name the folder Python was in when it made them, which is not
    # where the package puts it. Python itself is all that is needed.
    for command in (folder / "bin").iterdir():
        if command.is_dir() and not command.is_symlink():
            shutil.rmtree(command)
        elif not command.name.startswith("python"):
            command.unlink()
    import compileall

    # Forced, or what pip compiled is left as it is: valid only as long as its source keeps
    # its date, which rpmbuild changes. Python then compiled all of it at every start.
    compileall.compile_dir(
        str(library),
        force=True,
        quiet=1,
        workers=0,
        invalidation_mode=__import__("py_compile").PycInvalidationMode.UNCHECKED_HASH,
    )
    size = sum(path.stat().st_size for path in folder.rglob("*") if path.is_file())
    say(f"{folder}: {size / 1e6:.0f} MB")


def main():
    match sys.argv[1:]:
        case ["windows", out]:
            windows(out)
        case ["linux-python"]:
            print(python_download("linux"))
        case ["linux-latex", out]:
            linux_latex(out)
        case ["appimage-runtime"]:
            print(appimage_runtime())
        case ["text-sources"]:
            for path in text_sources():
                print(path)
        case ["native-libraries", folder, licences]:
            native_libraries(folder, licences)
        case ["macos-python"]:
            print(python_download("macos"))
        case ["macos-latex", out]:
            macos_latex(out)
        case ["cairo-sources"]:
            for path in cairo_sources():
                print(path)
        case ["macos-tools"]:
            print(tools("tools-macos", MACOS_TOOLS).parent)
        case ["finish", folder]:
            finish(folder)
        case _:
            sys.exit(__doc__)


if __name__ == "__main__":
    main()
