"""Combine the unmodified Tree provider with Views for the render cases."""
from pathlib import Path
import os

views = Path(os.environ["VIEWS"])
core = views.parent
seen = set()
with open("combined.lsrk", "w") as out:
    for folder, manifest in [(core, "base/join"), (core, "base/data.join"),
                             (core/"world", "join"), (core/"pose", "join"),
                             (core/"tree", "join")]:
        for rel in (folder/manifest).read_text().splitlines():
            # Standalone dense twin game programs have their own entry points.
            # Tree uses the World APIs, never these example implementations.
            if folder == core/"world" and rel.startswith("dense/"):
                continue
            path = folder / rel
            assert path not in seen
            seen.add(path)
            print(path.read_text().rstrip(), file=out)
    # The standalone build is the sole source of our implementation.
    standalone = Path("views.lsrk").read_text()
    for rel in (views/"deps").read_text().splitlines():
        path = core / rel
        part = path.read_text()
        assert standalone.startswith(part)
        standalone = standalone[len(part):]
        if path not in seen:
            print(part.rstrip(), file=out)
    print(standalone, file=out)
