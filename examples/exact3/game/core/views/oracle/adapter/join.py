"""Combine the unmodified Tree provider with Views for the render cases."""
from pathlib import Path
import os

views = Path(os.environ["VIEWS"])
core = views.parent
import sys
sys.path.insert(0,str(core / "oracle"))
from shared import joined, with_meter
from base.wire_provider import source as wire
seen = set()
with open("combined.lsrk", "w") as out:
    # Expose the published function bodies directly in the native ABI.
    shared = joined(meter=True, views=True)
    for row in Path(__file__).with_name("shared.tsv").read_text().splitlines():
        name = row.split()[1]
        marker = "\nfn " + name + "("
        assert shared.count(marker) == 1, name
        shared = shared.replace(marker, "\n@export_abi\npub fn " + name + "(")
    print(shared, file=out)
    print(wire(core, False), file=out)
    for folder, manifest in [(core, "base/join"), (core, "base/data.join"),
                             (core/"world", "join"), (core/"pose", "join"),
                             (core/"tree", "join")]:
        for rel in (folder/manifest).read_text().splitlines():
            path = folder / rel
            assert path not in seen
            seen.add(path)
            part = path.read_text()
            if path == core/"world/vendor/game/store/types.lsrk":
                part = with_meter(part)
            print(part.rstrip(), file=out)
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
