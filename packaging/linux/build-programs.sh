#!/usr/bin/env bash
# What every Linux package holds, built inside that distribution's build container, from
# the source at the current folder: the two programs, and Suit's own Python with Manim in
# it. PYTHON_ARCHIVE names the Python to start from (packaging/bundle.py linux-python).
#
#   packaging/linux/build-programs.sh TARGET
set -euo pipefail
target="${1:?usage: build-programs.sh TARGET}"

cargo build --release --locked -p suit -p suit-cli --target-dir "$target"

# The Python Suit brings, with exactly the packages all of Suit tests pass with.
rm -rf "$target/python"
tar -xzf "$PYTHON_ARCHIVE" -C "$target"
python="$target/python/bin/python3"
"$python" -m pip install --no-cache-dir --quiet --disable-pip-version-check \
    -r requirements.txt -c docker/constraints.txt
"$python" -c "import manim, manim_slides, cairo, manimpango"
"$python" packaging/bundle.py finish "$target/python"
