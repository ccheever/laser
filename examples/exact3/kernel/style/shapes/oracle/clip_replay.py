"""Include the clip-only storage tests in both mutation stages."""
from pathlib import Path
import os, sys
import fast, run


def tests():
    return run.tests()+"\n"+(run.here/"clip_tests.lsrk").read_text()


if __name__ == "__main__":
    path = Path(os.environ["KMUTATE_ROOT"])/"clip_replay.lsrk"
    if sys.argv[1:] == ["--fast"]:
        sys.exit(fast.replay(path, run.code(), tests()))
    path.write_text(run.code()+"\n"+tests())
    os.execv(os.environ["LASER"],[os.environ["LASER"],"test",str(path),"--json"])
