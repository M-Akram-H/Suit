#!/usr/bin/env python3
"""What Suit's installers bring with them besides Suit: a Python of Suit's own, Manim and
everything it needs installed into it, and on Windows a LaTeX (TinyTeX) for formulas.

    python3 packaging/bundle.py windows OUT    puts OUT/python and OUT/TinyTeX together,
                                               for the Windows setup (build-windows.sh)
    python3 packaging/bundle.py linux-python   fetches the Python the Fedora package is
                                               built with, and says where it is
    PYTHON packaging/bundle.py finish PYTHON-FOLDER
                                               takes out of a Python with Manim installed
                                               what Manim does not use, and compiles the
                                               rest; run with that Python (build-rpm.sh)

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
}

# TinyTeX (https://yihui.org/tinytex/): TeX Live, small. Its first edition has LaTeX and
# the fonts and packages most documents use; Manim also needs the four below.
TINYTEX = "v2026.11"
TINYTEX_WINDOWS_SHA256 = "375e8adec0177cd9ec6a1f8c76efe0c22b1a0c260e76a00386bcea52d88e5354"
CTAN = "https://mirror.ctan.org/systems/texlive/tlnet"
# What Manim's formulas use that TinyTeX's first edition does not have: the document
# class, the package it is cut out with, English for babel, and what turns the result
# into shapes. Each with whether it is macros (found under texmf-dist) or programs.
LATEX_PACKAGES = [
    ("standalone", "macros"),
    ("preview", "macros"),
    ("babel-english", "macros"),
    ("dvisvgm", "macros"),
    ("dvisvgm.windows", "programs"),
]

# py7zr, which reads 7-Zip archives, for TinyTeX's Windows download.
TOOLS = ["py7zr==1.0.0"]

# What the packages need on Windows besides what they need on Linux, which pip, unpacking
# for another system, cannot see: the colours of the command line.
WINDOWS_EXTRA = ["colorama==0.4.6"]


def say(*words):
    print("bundle:", *words, flush=True)


def sha256(path):
    digest = hashlib.sha256()
    with open(path, "rb") as file:
        for block in iter(lambda: file.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def fetch(url, name, check):
    """Downloads `url` into the downloads folder as `name`, unless it is there already, and
    returns its path. `check(path)` says whether the file is the one wanted."""
    DOWNLOADS.mkdir(parents=True, exist_ok=True)
    path = DOWNLOADS / name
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


def tools():
    """The Python environment with what this script needs beyond Python itself."""
    venv = WORK / "tools"
    python = venv / ("Scripts/python.exe" if os.name == "nt" else "bin/python")
    if not python.is_file():
        say("making", venv)
        subprocess.run([sys.executable, "-m", "venv", str(venv)], check=True)
        subprocess.run([str(python), "-m", "pip", "install", "-q", *TOOLS], check=True)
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


def latex_packages():
    """The LaTeX packages to add, downloaded, each checked against TeX Live's list."""
    database = fetch(f"{CTAN}/tlpkg/texlive.tlpdb.xz", "ctan/texlive.tlpdb.xz", lambda _: True)
    listed = lzma.decompress(database.read_bytes()).decode("utf-8", "replace")
    checksums = {}
    name = None
    for line in listed.splitlines():
        if line.startswith("name "):
            name = line[5:]
        elif line.startswith("containerchecksum ") and name:
            checksums[name] = line.split()[1]
    found = []
    for package, kind in LATEX_PACKAGES:
        if package not in checksums:
            sys.exit(f"bundle: TeX Live has no package {package}")
        digest = checksums[package]

        def matches(path, digest=digest):
            return hashlib.sha512(path.read_bytes()).hexdigest() == digest

        path = fetch(f"{CTAN}/archive/{package}.tar.xz", f"ctan/{package}.tar.xz", matches)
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

    for archive_path, kind in latex_packages():
        with tarfile.open(archive_path) as archive:
            for member in archive.getmembers():
                # What a package of macros has in tlpkg describes it, and goes to the
                # top; the rest is relative to texmf-dist.
                inside = kind == "macros" and not member.name.startswith("tlpkg/")
                archive.extract(member, target / "texmf-dist" if inside else target, filter="data")
    # Ghostscript, which dvisvgm needs only for PostScript, which Manim does not write.
    shutil.rmtree(target / "tlpkg" / "tlgs", ignore_errors=True)
    ls_r(target / "texmf-dist")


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
    """What a Linux Python with Manim does not need goes, and the rest is compiled, so that
    Python finds it ready where it cannot write: in /usr. Run with that Python."""
    folder = Path(folder).resolve()
    if Path(sys.executable).resolve().parent.parent != folder:
        sys.exit("bundle: finish is to be run with the Python in the folder it finishes")
    library = folder / "lib" / f"python{sys.version_info[0]}.{sys.version_info[1]}"
    for unused in ["tkinter", "idlelib", "turtledemo", "test", "lib-dynload/_tkinter.cpython-312-x86_64-linux-gnu.so"]:
        path = library / unused
        if path.is_dir():
            shutil.rmtree(path)
        else:
            path.unlink(missing_ok=True)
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

    compileall.compile_dir(
        str(library),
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
        case ["finish", folder]:
            finish(folder)
        case _:
            sys.exit(__doc__)


if __name__ == "__main__":
    main()
