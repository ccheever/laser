"""Compare the original client with two checked worker replacements."""
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent/"composition"))
from schedules import replay, resolve


def report(d):
    extra = [(a, b) for a in ("fused_value_score", "short_value_score")
             for b in ("sable_score", "coral_score")]
    if sys.argv[3:] == ["staged"]:
        extra.append(("fused_value_score", "short_value_score"))
    replay.report(d, extra)


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) not in (3, 4) or sys.argv[3:] not in ([], ["variants"], ["staged"]):
        raise SystemExit("use assertions and supply COMMAND DIRECTORY [variants|staged]")
    path = Path(sys.argv[2]).resolve()
    roots = (HERE, HERE/"wide")
    if len(sys.argv)==4:
        first = "carry" if sys.argv[3]=="variants" else "staged"
        roots = (path.parent/first, path.parent/"double")
    for slot, root in zip(("fused", "short"), roots):
        assert (root/"client.lsrk").read_bytes() == (replay.HERE/"ochre/selected/client.lsrk").read_bytes()
        replay.K[slot] = root
        replay.BLOCKS[slot] = "patch.acc,patch.extra" if root.name=="staged" else "patch.acc"
    {"build": replay.build, "prepare": lambda d: replay.prepare(d, resolve),
     "measure": replay.measure, "report": report}[sys.argv[1]](path)
