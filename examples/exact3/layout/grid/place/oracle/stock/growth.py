"""Exercise both allocation thresholds without asking for multi-GiB tables."""
from pathlib import Path


def scaled_growth():
    # Keep the original guards and loops in an additional pair of K functions.
    # Only the table ceiling changes. The full join uses the unscaled versions.
    extra = []
    for path, name in (("cells", "cell_rehash"), ("cursors", "cursor_grow")):
        source = Path(path + ".lsrk").read_text()
        start = source.index("fn gd_" + name + "(")
        body = source[start:source.index("\nfn ", start)]
        assert body.count("536870912") == 1
        extra.append(body.replace("fn gd_", "fn gd_scaled_", 1).replace("536870912", "8"))
    return "\n".join(extra) + "\n"
