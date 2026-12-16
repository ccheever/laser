"""Join the crate's K files into one program. Vendored base files keep their
import lines on disk (they are byte-identical snapshots); the join drops them
because every imported name is in the same joined file."""
import re, sys
from pathlib import Path

BASE = ["vendor/base/fields.lsrk", "vendor/base/text.lsrk", "vendor/base/radix.lsrk", "vendor/base/number.lsrk", "vendor/base/toml/reader.lsrk", "vendor/base/toml/position.lsrk", "vendor/base/toml/diagnostic.lsrk", "vendor/base/toml/render.lsrk", "vendor/base/toml/projection.lsrk"]
DIAG = ["vendor/diag/" + n + ".lsrk" for n in ("types", "text", "pool", "parse", "json", "record")]
OWN = ["unicode.lsrk", "cite.lsrk", "pool.lsrk", "path.lsrk", "record.lsrk", "tree.lsrk", "copied.lsrk", "answer.lsrk", "discover.lsrk", "checks.lsrk", "cli.lsrk", "lib.lsrk"]
FILES = BASE + DIAG + OWN

def joined(root="."):
    root = Path(root)
    parts = []
    for name in FILES:
        text = (root / name).read_text()
        if name in BASE:
            text = re.sub(r"(?m)^from [^\n]*\n", "", text)
        parts.append(text)
    return "\n".join(parts)

if __name__ == "__main__":
    Path(sys.argv[1]).write_text(joined(sys.argv[2] if len(sys.argv) > 2 else "."))
