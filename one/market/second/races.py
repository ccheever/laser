"""Which calls of an author race versions, and which of them could one call of `time NEW … --old OLD --ran COMMAND` have replaced? races.py NAME=TRANSCRIPT:FIRST …, where FIRST is the number of the call that showed the first right program.

A call races if its command runs something that reads a clock for the library. It writes if it also changes or makes a program. A race that comes with a new version costs no call of its own, so what the
command could have saved is: the calls that only race or only make a harness, and the variants that were tried one after the other and could have run in one race."""
import re
import sys

from effort import load

RACES = re.compile(r"harness\.py|clock|speed|time_|timing|bench|race|--time|compare|/time |phase|laser\.py time", re.I)
WRITES = re.compile(r"cat >|write_text|\.replace\(|sed -i|open\([^)]*[\"']w|cp \S+\.lsr|<<")


def main(args):
    for a in args:
        name, rest = a.split("=", 1)
        path, first = rest.rsplit(":", 1)
        calls, _ = load(path)
        after = calls[int(first) + 1:]
        kinds = {"races only": [], "races a new version": [], "neither": []}
        for i, x in enumerate(after, int(first) + 1):
            text = "\n".join(t[2].get("command") or t[2].get("content") or "" for t in x["tools"])
            kinds["neither" if not RACES.search(text) else "races a new version" if WRITES.search(text) else "races only"].append(i)
        print(f"{name}: {len(after)} calls after the first right program (call {first})")
        for k, v in kinds.items():
            print(f"  {k}: {len(v)}" + (f"  {v}" if k != "neither" else ""))


if __name__ == "__main__":
    main(sys.argv[1:])
