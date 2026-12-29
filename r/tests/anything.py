"""laser.py for programs that chance has written: it takes what nobody can have meant, too. Those rules look at the author, and here is none. What is left of them is for `wrong.txt`.
LASER_AT=folder asks the compiler in there, which may have a mistake in it on purpose."""
import os
import sys
from pathlib import Path

sys.path.insert(0, os.environ.get("LASER_AT") or str(Path(__file__).resolve().parent.parent))
import units  # noqa: E402
from readings import Readings  # noqa: E402


def anything():
    """From here on this process takes everything that has a meaning."""
    Readings.refuse = lambda self, at, what: None


if __name__ == "__main__":
    os.environ["LASER_CACHE"] = str(units.cache() / "anything")         # what is kept here was never looked at
    anything()
    import laser
    sys.exit(laser.main())
