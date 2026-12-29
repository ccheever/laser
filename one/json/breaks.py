"""Row 6 of the test in LLP 0068.002: PICKED.md names five checks that matter. Each is broken here once, and `stops` has to list it. breaks.py COMPILER"""
import re, shutil, subprocess as sp, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
HERE, tool = Path(__file__).resolve().parent, Path(sys.argv[1], "laser.py")
BREAKS = [                                                  # which check, the file, what stands there, what stands there now, and the function that has to be listed
    ("1. a child's number is that of a value that is there", "read.lsrr", "		m.value = got.value\n", "		m.value = got.value + 1\n", "value"),
    ("2. a string lies inside of the text", "read.lsrr", "	d.nodes.add(Node(kind:, from: start, to: d.text.len))", "	d.nodes.add(Node(kind:, from: start, to: d.text.len + 1))", "plain_value"),
    ("3. a look into the map stays inside of its slots", "doc.lsrr", "	return at + 1 if at + 1 < len else 0", "	return at + 1 if at < len else 0", "after"),
    ("4. nothing is read behind the end of the text", "text.lsrr", "	while at < text.len and is_space(text[at]): at += 1", "	while is_space(text[at]): at += 1", "skip_space"),
    ("5. the writer never comes back from nothing", "write.lsrr", "		if open.steps.len == 0: return\n", "", "write_value"),
]
def one(x):
    what, file, old, new, name = x
    with tempfile.TemporaryDirectory() as d:
        for f in (HERE / "tuned").glob("*.lsrr"):
            shutil.copy(f, d)
        p = Path(d, file); t = p.read_text(); assert t.count(old) == 1, old; p.write_text(t.replace(old, new))
        out = sp.run([sys.executable, "-B", tool, "stops", Path(d, "json.lsrr"), name, "--seconds", "60"], capture_output=True, text=True).stdout
    said = re.findall(r"^    (.*)", out, re.M)
    return f"{'listed' if said else 'NOT LISTED'}  {what}: {'; '.join(said)}"
with ThreadPoolExecutor(5) as pool:
    said = list(pool.map(one, BREAKS))
print(*said, sep="\n")
sys.exit(any(x.startswith("NOT") for x in said))
