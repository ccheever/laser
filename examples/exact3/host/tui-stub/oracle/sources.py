"""Build the archive and per-module test programs from the same sources."""
from pathlib import Path
import re

MODULES = {
    "native": ("native",),
    "status": ("status",),
    "shape": ("shape",),
    "hot": ("hot",),
    "metrics": ("metric",),
    "ring": ("ring",),
    "wake": ("wake",),
    "labels": ("labels", "diagnostics"),
}
SURFACE = {
    "signature": ("signature",),
    "frames": ("frames",),
    "session": ("session",),
    "conversion": ("conversion",),
    "properties": ("properties",),
    "args": ("args",),
}
MODULES.update(SURFACE)


def implementation(name):
    return Path("surface" if name in SURFACE else "reload", f"{name}.lsrk")


def test_file(name):
    return Path("surface" if name in SURFACE else ".", "oracle", f"{name}.lsrk")


TERMINAL = [
    "vendor/base/table.lsrk",
    "vendor/host/terminal/shared.lsrk",
    "vendor/base/codec.lsrk",
    "vendor/base/radix.lsrk",
    "vendor/host/terminal/color.lsrk",
    "vendor/host/terminal/image.lsrk",
    "vendor/host/terminal/surface.lsrk",
]
PLAN = ["vendor/plan/" + f + ".lsrk" for f in ("types", "reader", "writer")]
VALUES = ["vendor/plan/values/" + f + ".lsrk"
          for f in ("slots", "scalar", "page", "fields", "shared", "text", "value", "encode")]
LABELS = [
    "vendor/base/text.lsrk",
    "vendor/grants/text.lsrk",
    "vendor/grants/codec.lsrk",
    "vendor/grants/sha256.lsrk",
    "vendor/plan/kernel-helpers/types.lsrk",
    "vendor/plan/kernel-helpers/debug.lsrk",
]
VENDORS = [*LABELS, *TERMINAL, *PLAN, *VALUES]


def read(*files):
    # Both owners import the same TermKey. Join its unchanged declaration
    # once beside the private terminal functions in the scratch source.
    text = "\n".join(Path(f).read_text() for f in files)
    if "vendor/host/terminal/shared.lsrk" in files:
        text = text.replace('from "shared.lsrk" import TermKey\n', '')
    return text


def production():
    parts = [read(*VENDORS)]
    imports = []
    for name in MODULES:
        code = read(implementation(name))
        while code.startswith("from "):
            declaration, code = code.split("\n", 1)
            if declaration not in imports:
                imports.append(declaration)
        parts.append(code)
    return "\n".join(imports + parts)


def suite():
    return read(*(test_file(name) for name in MODULES))


def focused(name, answers):
    # The hot owner imports types.lsrk directly from its scratch sibling.
    prior = "" if read(implementation(name)).startswith("from ") else read("types.lsrk")
    if name == "properties":
        prior = read("surface/session.lsrk")
    if name == "metrics":
        prior += read("vendor/base/text.lsrk")
    if name == "labels":
        prior += read(*LABELS)
    if name == "args":
        prior += read("vendor/base/text.lsrk", *PLAN, *VALUES)
    if name == "conversion":
        prior += read("vendor/base/text.lsrk", *PLAN)
    if name == "frames":
        prior += read("vendor/base/text.lsrk", *TERMINAL)
    prefixes = tuple("pub fn test_tui_" + part for part in MODULES[name])
    cases = "".join(case for case in re.split("(?=pub fn test_)", answers)
                    if case.startswith(prefixes))
    assert cases, name
    extra = read("vendor/base/text.lsrk") if name == "signature" else ""
    return prior, extra + read(test_file(name)) + cases
