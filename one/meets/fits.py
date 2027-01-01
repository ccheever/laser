"""Does the C of a question still fit together when it is cut? clang looks at the types and runs nothing, so this can ask about all of them.

    python3 -B one/meets/fits.py PROCESSES QUESTIONS… [--cut OTHER_CUT.py]

QUESTIONS are files from `questions.py`. It finds a name that is used before its definition. And it finds an address that is given, without a cast, to what takes another type. That is the
one form that `cut.py` can't see, since it takes types to see it."""
import importlib.util
import os
import pickle
import re
import subprocess
import sys
import tempfile
import zlib
from collections import Counter
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

os.environ.setdefault("LASER_CACHE", tempfile.mkdtemp())
HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[1] / "r")]
STUBS = """typedef unsigned short VER;
void __CPROVER_assume(int); void __CPROVER_assert(int, const char *); double __CPROVER_round_to_integrald(double, int); float __CPROVER_round_to_integralf(float, int);
#define SAYS(k) 1
#define ASKED(x) 1
"""
ASK = ["clang", "-fsyntax-only", "-Wno-everything", "-ferror-limit=0", *("-Werror=" + w for w in ("incompatible-pointer-types", "int-conversion", "implicit-function-declaration", "excess-initializers"))]


def some(job):
    from content import placed
    from guess import with_
    from question import prelude
    way, group = job
    spec = importlib.util.spec_from_file_location("tried", way)
    tried = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(tried)
    said = Counter()
    with tempfile.TemporaryDirectory() as d:
        for i, z in enumerate(group):
            t = zlib.decompress(z).decode()
            for how, x in (("whole", t), ("cut", tried.cut(t))):
                for mode in ("", "#define CONTENT\n"):
                    Path(d, f"{i}.{how}.{len(mode)}.c").write_text(placed(mode + STUBS + with_(prelude() + x, ()), set()))
        files = sorted(os.listdir(d))
        got = subprocess.run([*ASK, *files], cwd=d, capture_output=True, text=True)
    said["files"] = len(files)
    for how, what in {(m[1], m[2]) for m in re.finditer(r"^\d+\.(whole|cut)\.\d+\.c:\d+:\d+: (?:fatal )?error: (.*)", got.stderr, re.M)}:
        if "loses integer precision" not in what:
            said[f"{how}: {what[:160]}"] += 1
    return said


if __name__ == "__main__":
    args = sys.argv[1:]
    way = args.pop(args.index("--cut") + 1) if "--cut" in args else str(HERE / "cut.py")
    processes, *files = [a for a in args if a != "--cut"]
    texts = sorted({z for f in files for z in pickle.loads(Path(f).read_bytes()).values()})
    with ProcessPoolExecutor(int(processes)) as pool:
        all_ = sum(pool.map(some, [(way, texts[i:i + 20]) for i in range(0, len(texts), 20)]), Counter())
    many = all_.pop("files")
    print(f"{len(texts)} different questions, whole and cut, without and with what is known of elements: {many} files, {len(all_)} kinds of errors")
    for what, n in all_.most_common(20):
        print(f"   {n} {what}")
    sys.exit(bool(all_))
