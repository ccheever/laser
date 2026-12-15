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
VENDORS = [
    "vendor/base/text.lsrk",
    "vendor/grants/text.lsrk",
    "vendor/grants/codec.lsrk",
    "vendor/grants/sha256.lsrk",
    "vendor/plan/kernel-helpers/types.lsrk",
    "vendor/plan/kernel-helpers/debug.lsrk",
]


def read(*files):
    return "\n".join(Path(f).read_text() for f in files)


def production():
    parts = [read(*VENDORS)]
    imports = []
    for name in MODULES:
        code = read(f"reload/{name}.lsrk")
        while code.startswith("from "):
            declaration, code = code.split("\n", 1)
            if declaration not in imports:
                imports.append(declaration)
        parts.append(code)
    return "\n".join(imports + parts)


def suite():
    return read(*(f"oracle/{name}.lsrk" for name in MODULES))


def focused(name, answers):
    # The hot owner imports types.lsrk directly from its scratch sibling.
    prior = "" if name == "hot" else read("types.lsrk")
    if name == "metrics":
        prior += read("vendor/base/text.lsrk")
    if name == "labels":
        prior += read(*VENDORS)
    prefixes = tuple("pub fn test_tui_" + part for part in MODULES[name])
    cases = "".join(case for case in re.split("(?=pub fn test_)", answers)
                    if case.startswith(prefixes))
    assert cases, name
    return prior, read(f"oracle/{name}.lsrk") + cases
