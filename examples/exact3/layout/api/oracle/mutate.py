"""A compiler rejection never counts as a killed behavioral mutation."""
import json
import subprocess
from run import LASER, OUT, join

seeds = [
    ("measurement count", "source.reads+1", "source.reads+2"),
    ("source failure", "failure: source.failure", "failure: LA_LEAF_FAILURE_HAS_CHILDREN"),
    ("reject negative extent", "size>=0 and limits.min_content>=0", "size>=-1 and limits.min_content>=-1"),
    ("definite axis", "axis==LA_HOST_AXIS_DEFINITE: return extent", "axis==LA_HOST_AXIS_DEFINITE: return 0"),
]
source = join(["core/tests.lsrk"])
failed = []
for i, (name, old, new) in enumerate(seeds):
    assert source.count(old) == 1, (name, source.count(old))
    path = OUT / f"seed{i}.lsrk"
    path.write_text(source.replace(old, new))
    p = subprocess.run([LASER, "test", path, "--target=native64", "--json"],
                       text=True, stdout=subprocess.PIPE)
    report = json.loads(p.stdout)
    print(name, report["failed"])
    if p.returncode == 0 or report["failed"] == 0:
        failed.append(name)
assert not failed, failed
print(f"{len(seeds)} mutations detected")
