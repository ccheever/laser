"""`laser.py where` against a program of which it is known where the time, the copies and the memory are: once as a program, and once as a library that a program in C runs on a thread of its own."""
import re
import subprocess as sp
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).parent
FILE = HERE / "where.lsrr"
C = """#include <pthread.h>
#include <stdint.h>
uint64_t all_of_it(uint32_t); static uint64_t got;
static void *run(void *x) { got = all_of_it(64000); return 0; }
int main(void) { pthread_t t; pthread_create(&t, 0, run, 0); pthread_join(t, 0); return got == 1; }
"""


def look(*more):
    done = sp.run([sys.executable, "-B", HERE.parent / "laser.py", "where", FILE, *more], capture_output=True, text=True)
    bad, line = [], {}
    for m in re.finditer(r"^ *([\d.]+) % +([\d.]+) % +(–|[\d.,]+ \w+) +(–|[\d.,]+ \w+)  where\.lsrr:\d+  (.*)", done.stdout, re.M):
        line[m[5].split("//")[-1].strip()] = float(m[1]), float(m[2]), m[3], m[4]
    here = lambda what: line.get(what, (0, 0, "", ""))
    if done.returncode or not line:
        return done.stdout + done.stderr
    # 1,000 times 200,000 bytes, and 1,000 times 250,000 words
    for what, ok in (("the time", here("the time")[0] > 60), ("with its calls", here("through ten calls")[1] > 60 > here("through ten calls")[0]), ("the copies", here("the copies")[2:] == ("200 MB", "200 MB")),
                     ("the memory", here("the memory")[2:] == ("–", "1.0 GB")), ("the sums", re.search(r"Copied: 200 MB\. Asked for: 1\.2 GB", done.stdout)), ("nothing else", len(line) < 9)):
        if not ok:
            bad.append(what)
    return f"not as it is: {', '.join(bad)}\n{done.stdout}" if bad else ""


with tempfile.TemporaryDirectory() as d:
    c = Path(d, "main.c")
    c.write_text(C)
    out = look() + look("--ran", f"clang -O2 {c} {{}} -o {d}/it && {d}/it")
if out:
    sys.exit(out)
