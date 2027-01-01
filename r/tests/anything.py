"""laser.py for programs that chance has written: it takes what nobody can have meant, too. Those rules look at the author, and here is none. What is left of them is for `wrong.txt`.
LASER_AT=folder asks the compiler in there, which may have a mistake in it on purpose."""
import os
import re
import sys
from pathlib import Path

sys.path.insert(0, os.environ.get("LASER_AT") or str(Path(__file__).resolve().parent.parent))
import units  # noqa: E402
from readings import Readings  # noqa: E402


def anything():
    """From here on this process takes everything that has a meaning."""
    Readings.refuse = lambda self, at, what: None


def counted(text):
    """This C, but it counts how often some turns ran at once, how often a block of them was given up, and how often C knew how many turns there are."""
    text = re.sub(r"^(if \(.*\)) (break|goto out);$", r"\1 { undone++; \2; }", text, flags=re.M)
    text = re.sub(r"^i \+= \d+;", r"\g<0> done++;", text, flags=re.M)
    text = re.sub(r"(?<!\} else\n)^(if \(KNOWN_\(last - i\)\) \{ LATER_\n)?for \(; i < last; i\+\+\) \{$", r"done += i < last; \g<0>", text, flags=re.M)
    return "extern unsigned long long done, undone, knew;\n" + re.sub(r"if \(KNOWN_\(last - i\)\) \{ LATER_$", "if (KNOWN_(last - i)) { knew++; LATER_", text, flags=re.M)


if __name__ == "__main__":
    os.environ["LASER_CACHE"] = str(units.cache() / "anything")         # what is kept here was never looked at
    anything()
    import laser
    sys.exit(laser.main())
