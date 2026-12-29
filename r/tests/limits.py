"""A proof has a limit on its work and not on the time that passes, or a busy machine would prove less. python3 -B tests/limits.py"""
import subprocess as sp
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import clock
from remember import Jobs, run

WAITS = [sys.executable, "-c", "import time; time.sleep(1.6); print('done')"]      # as if others had the processor for longer than the limit
WORKS = [sys.executable, "-c", "while 1: pass"]


def ends(ask):
    try:
        return ask()
    except sp.TimeoutExpired:
        return "late"


def main():
    bad, asks = [], {"run": lambda cmd: run(cmd, 1, Jobs()).stdout, "worked": lambda cmd: clock.worked(cmd, 1)[0].stdout}
    for name, ask in asks.items():
        for what, cmd, right in (("waits", WAITS, "done\n"), ("works", WORKS, "late")):
            if (got := ends(lambda: ask(cmd))) != right:
                bad.append(f"{name}: what {what} gave {got!r} and not {right!r}")
    _, took = clock.worked([sys.executable, "-c", "import time\nwhile time.process_time() < 0.5: pass"], 5)
    if not 0.4 < took < 1.5:
        bad.append(f"half a second of work was told as {took:.2f} s")
    clock.WALL = 1                                          # what only waits is given up in the end
    if (got := ends(lambda: clock.worked(WAITS, 1)[0].stdout)) != "late":
        bad.append(f"what waits for ever gave {got!r}")
    print("\n".join(bad) or "a proof is ended for its work and not for the time that passes")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main())
