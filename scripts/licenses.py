#!/usr/bin/env python3
"""Writes assets/licenses.txt, which the app shows under "Licencje".

Run it after the dependencies have changed: python3 scripts/licenses.py
"""

import json
import os
import pathlib
import subprocess

ROOT = pathlib.Path(__file__).parent.parent
# Uxide takes what an app for Windows needs only with this flag.
TARGETS = {
    "aarch64-linux-android": "",
    "aarch64-apple-ios": "",
    "x86_64-pc-windows-gnu": "--cfg uxide_windows",
}


def cargo(*arguments, flags=""):
    environment = {**os.environ, "RUSTFLAGS": flags}
    return subprocess.run(["cargo", *arguments], cwd=ROOT, env=environment, check=True, capture_output=True, text=True).stdout


def copyrights(package):
    """The lines about the owners in the MIT license of a crate, or its authors."""
    folder = pathlib.Path(package["manifest_path"]).parent
    for file in sorted(folder.glob("[Ll][Ii][Cc][Ee][Nn][Ss][Ee]*")):
        lines = [line.strip() for line in file.read_text(errors="replace").splitlines()]
        found = [line for line in lines if line.lower().startswith("copyright (c)") and "[" not in line]
        if found:
            return found
    return package["authors"]


used = set()
for target, flags in TARGETS.items():
    tree = cargo("tree", "--target", target, "-e", "normal,no-proc-macro", "--prefix", "none", "-f", "{p}", flags=flags)
    used |= {tuple(line.split()[:2]) for line in tree.splitlines()}

crates = []
for package in json.loads(cargo("metadata", "--format-version", "1"))["packages"]:
    if (package["name"], "v" + package["version"]) in used and package["source"]:
        crates.append("\n".join([f"{package['name']} ({package['license']})", *copyrights(package)]))

MIT = """Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE."""

font = (ROOT / "assets/fonts/LICENSE.txt").read_text().replace("-" * 59 + "\n", "").strip()
parts = [
    "Biblioteki użyte w aplikacji. Licencja MIT, której tekst jest niżej, obejmuje wszystkie poza ryu (Boost Software License 1.0).",
    *sorted(crates, key=str.lower),
    "MIT License",
    MIT,
    "Fonty Barlow i Barlow Condensed:",
    font,
]
(ROOT / "assets/licenses.txt").write_text("\n\n".join(parts) + "\n")
