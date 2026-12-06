#!/usr/bin/env python3
"""Writes the notices of the Rust crates built into suit and suit-cli, which their
licences (MIT, Apache-2.0, BSD and the like) ask to come with the programs:

    python3 packaging/rust-notices.py           writes packaging/licenses/RUST-CRATES.txt
    python3 packaging/rust-notices.py --check   says whether that file is up to date

Every installer brings the file. It lists the crates of Windows, Linux and Macs, those
built into the programs only (not those used only while building them), each with the
licence Suit uses it under where it offers a choice, and that licence's text as the crate
has it. It is made from Cargo.lock and the crates' sources Cargo has downloaded; the
installers' builds stop if Cargo.lock changed since (--check).
"""

import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "packaging" / "licenses" / "RUST-CRATES.txt"
PROGRAMS = ("suit", "suit-cli")
PLATFORMS = ("x86_64-unknown-linux-gnu", "x86_64-pc-windows-gnu", "aarch64-apple-darwin")

# Where a crate offers a choice, the first of these it offers. None is copyleft.
PREFERRED = [
    "MIT",
    "Apache-2.0",
    "Apache-2.0 WITH LLVM-exception",
    "BSD-3-Clause",
    "BSD-2-Clause",
    "ISC",
    "Zlib",
    "0BSD",
    "Unlicense",
    "BSL-1.0",
    "Unicode-3.0",
    "OFL-1.1",
    "Ubuntu-font-1.0",
]

# How each licence's text is recognised among a crate's files.
SIGNS = {
    "MIT": ["Permission is hereby granted, free of charge"],
    "Apache-2.0": ["Apache License", "Version 2.0"],
    "Apache-2.0 WITH LLVM-exception": ["Apache License", "LLVM Exceptions"],
    "BSD-3-Clause": ["Redistribution and use in source and binary forms", "endorse or promote"],
    "BSD-2-Clause": ["Redistribution and use in source and binary forms"],
    "ISC": ["Permission to use, copy, modify, and/or distribute this software"],
    "0BSD": ["Permission to use, copy, modify, and/or distribute this software"],
    "Zlib": ["This software is provided 'as-is'", "plainly marked"],
    "Unlicense": ["This is free and unencumbered software released into the public domain"],
    "BSL-1.0": ["Boost Software License"],
    "Unicode-3.0": ["UNICODE LICENSE V3"],
    "OFL-1.1": ["SIL OPEN FONT LICENSE"],
    "Ubuntu-font-1.0": ["UBUNTU FONT LICENCE"],
}

LICENCE_FILE = re.compile(r"^(LICEN[CS]E|COPYING|COPYRIGHT|UNLICENSE|NOTICE)", re.IGNORECASE)


def lock_digest():
    return hashlib.sha256((ROOT / "Cargo.lock").read_bytes()).hexdigest()


def metadata(platform):
    command = ["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", platform]
    return json.loads(subprocess.run(command, cwd=ROOT, check=True, capture_output=True).stdout)


def built_in():
    """The crates compiled into the programs on any of the platforms, by id."""
    packages = {}
    for platform in PLATFORMS:
        meta = metadata(platform)
        by_id = {package["id"]: package for package in meta["packages"]}
        nodes = {node["id"]: node for node in meta["resolve"]["nodes"]}
        members = set(meta["workspace_members"])
        todo = [id for id, package in by_id.items() if package["name"] in PROGRAMS and id in members]
        seen = set()
        while todo:
            id = todo.pop()
            if id in seen:
                continue
            seen.add(id)
            package = by_id[id]
            # A procedural macro runs while building, and is not in the program.
            if any("proc-macro" in target["kind"] for target in package["targets"]):
                continue
            if id not in members:
                packages[id] = package
            for dep in nodes[id]["deps"]:
                if any(kind["kind"] is None for kind in dep["dep_kinds"]):
                    todo.append(dep["pkg"])
    return sorted(packages.values(), key=lambda package: (package["name"], package["version"]))


def parse(expression):
    """An SPDX expression as nested ("AND"|"OR", [parts]) and licence names."""
    tokens = re.findall(r"\(|\)|[^\s()]+", expression.replace("/", " OR "))
    position = 0

    def term():
        nonlocal position
        if tokens[position] == "(":
            position += 1
            inner = either()
            position += 1
            return inner
        name = tokens[position]
        position += 1
        if position < len(tokens) and tokens[position] == "WITH":
            name = f"{name} WITH {tokens[position + 1]}"
            position += 2
        return name

    def both():
        nonlocal position
        parts = [term()]
        while position < len(tokens) and tokens[position] == "AND":
            position += 1
            parts.append(term())
        return parts[0] if len(parts) == 1 else ("AND", parts)

    def either():
        nonlocal position
        parts = [both()]
        while position < len(tokens) and tokens[position] == "OR":
            position += 1
            parts.append(both())
        return parts[0] if len(parts) == 1 else ("OR", parts)

    return either()


def choose(tree):
    """The licences Suit uses a crate under: all of an AND, the most preferred of an OR."""
    if isinstance(tree, str):
        if tree not in PREFERRED:
            sys.exit(f"rust-notices: a licence Suit does not take crates under: {tree}")
        return [tree]
    kind, parts = tree
    if kind == "AND":
        return [name for part in parts for name in choose(part)]
    options = []
    for part in parts:
        try:
            names = choose(part)
        except SystemExit:
            continue
        options.append((max(PREFERRED.index(name) for name in names), names))
    if not options:
        sys.exit(f"rust-notices: no licence Suit takes crates under in {tree}")
    return min(options)[1]


def texts(package, licences):
    """The crate's own texts of `licences`, and its NOTICE files."""
    folder = Path(package["manifest_path"]).parent
    files = sorted(path for path in folder.iterdir() if path.is_file() and LICENCE_FILE.match(path.name))
    # Fonts a crate brings each come with their own licence, in a folder of their own.
    fonts = sorted(path for sub in ("fonts", "licenses", "LICENSES") for path in (folder / sub).glob("*.txt"))
    contents = {path: path.read_text(errors="replace").strip() for path in files + fonts}
    found = []
    for licence in licences:
        matching = [path for path, text in contents.items() if all(sign in text for sign in SIGNS[licence])]
        # Two files may carry the same licence, as LICENSE and LICENSE-MIT: their names
        # say which is meant.
        named = [path for path in matching if licence.split()[0].split("-")[0].upper() in path.name.upper()]
        found.append((licence, (named or matching or [None])[0]))
    used = {path for _, path in found}
    notices = [path for path in files if path.name.upper().startswith("NOTICE")]
    notices += [path for path in fonts if path not in used]
    return found, notices, contents


def write():
    packages = built_in()
    canonical = {}
    entries = []
    for package in packages:
        expression = package.get("license")
        if not expression:
            sys.exit(f"rust-notices: {package['name']} {package['version']} says no licence")
        licences = choose(parse(expression))
        found, notices, contents = texts(package, licences)
        for licence, path in found:
            if path is not None:
                canonical.setdefault(licence, contents[path])
        entries.append((package, licences, found, notices, contents))

    blocks = {}
    for package, licences, found, notices, contents in entries:
        parts = []
        for licence, path in found:
            if path is not None:
                parts.append(contents[path])
            elif licence in canonical:
                # The crate brings no text of its licence: the licence's text as other
                # crates have it, with this crate's authors.
                authors = ", ".join(package.get("authors") or [f"the {package['name']} authors"])
                parts.append(f"Copyright (c) {authors}\n\n{canonical[licence]}")
            else:
                sys.exit(f"rust-notices: no text of {licence} for {package['name']}")
        parts += [contents[path] for path in notices]
        block = "\n\n".join(parts)
        blocks.setdefault(block, []).append(f"{package['name']} {package['version']}")

    lines = [
        "Rust crates built into Suit (suit and suit-cli)",
        "",
        "Suit is built with these crates. Each is under its own licence, not Suit's; where a",
        "crate may be used under one of several, the one named here is the one Suit uses.",
        "Their notices and licences follow the list, as each crate has them.",
        "",
        f"Made by packaging/rust-notices.py from Cargo.lock {lock_digest()}",
        "",
    ]
    width = max(len(f"{p['name']} {p['version']}") for p, *_ in entries)
    for package, licences, *_ in entries:
        lines.append(f"{package['name'] + ' ' + package['version']:<{width}}  {' AND '.join(licences)}")
    for block, names in blocks.items():
        lines += ["", "", "=" * 78, ", ".join(names), "=" * 78, "", block]
    OUT.write_text("\n".join(lines) + "\n")
    print(f"rust-notices: {len(packages)} crates, {OUT.stat().st_size // 1000} kB: {OUT.relative_to(ROOT)}")


def check():
    stamp = f"Cargo.lock {lock_digest()}"
    if not OUT.exists() or stamp not in OUT.read_text():
        sys.exit("rust-notices: Cargo.lock changed; run python3 packaging/rust-notices.py")


if __name__ == "__main__":
    match sys.argv[1:]:
        case []:
            write()
        case ["--check"]:
            check()
        case _:
            sys.exit(__doc__)
