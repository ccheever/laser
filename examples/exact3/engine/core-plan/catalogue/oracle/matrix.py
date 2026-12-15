"""Cross-check every ordered table projection exported by the native bridge."""
import ast
import os
import re
import shutil
import subprocess
from pathlib import Path


def emit(work, run):
    shutil.copy(Path("oracle/adapter/constants.rs"), work)
    run(2, "rustc", "--edition=2021", "constants.rs", "-L", "abi",
        "-lstatic=catalogue", "-o", "matrix")
    return work / "matrix"


def contents(source, name):
    declaration = source.split("const " + name + ":", 1)[1]
    return declaration.split("=", 1)[1].split("&[", 1)[1].split("];", 1)[0]


def array(source, name):
    # These schema words are ASCII and use the same tuple syntax as Python.
    return ast.literal_eval("[" + contents(source, name) + "]")


def keys(source, name):
    return re.findall(r'^\("([^"]+)",', contents(source, name), re.M)


def compare(program, mask, original):
    actual = subprocess.check_output(
        [program, str(mask), "false", "false", "false"], text=True, env=dict(os.environ, CP_CHECK_TABLES="1"))
    total = 0
    for name in ("NODES", "PROPS", "STYLES", "ROLES", "STATES",
                 "PAGE_TABLES", "KEYBOARDS"):
        rows = array(original, name) if "const " + name + ":" in original else []
        assert rows == array(actual, name), (mask, name)
        total += len(rows)
    for name in ("SUPPORT", "LIST_SUPPORT"):
        rows = keys(original, name)
        assert rows == keys(actual, name), (mask, name)
        total += len(rows)
    rows = [t[0] for t in array(original, "UNREAD")]
    assert rows == array(actual, "UNREAD"), (mask, "UNREAD")
    return total + len(rows)
