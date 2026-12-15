"""Resolve render-core's record import when joining its types in this module."""
from pathlib import Path

def join(files):
    parts = []
    for path in files:
        text = Path(path).read_text()
        if path == "vendor/render-core/projection.lsrk":
            names = ("RcExtent", "RcPassTarget")
            for name in names:
                assert sum(f"pub record {name}:" in s for s in parts) == 1
            header = 'from "types.lsrk" import ' + ", ".join(names) + "\n"
            assert text.startswith(header)
            text = text[len(header):]
        parts.append(text)
    return "\n".join(parts)
