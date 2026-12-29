# Words and punctuation marks, without comments: the same count for both languages. (tiktoken is not here.)
import os, re
here = os.path.dirname(os.path.abspath(__file__))
def count(s): return len(re.findall(r"\w+|[^\w\s]", re.sub(r"//.*", "", s)))
doors = {"varint", "base64", "lz", "split", "split_count", "split_copy"}     # only there for C, as rust/doors.rs is
total = [0, 0, 0]
print("program,laser,laser_doors,rust")
for n in "sum search hash sort varint table utf8 base64 sieve tree lz split fault".split():
    s = open(f"{here}/s/{n}.lsrr").read()
    parts = re.split(r"(?m)^(?=pub fn |fn |record |sum |const |// )", s)
    door = sum(count(p) for p in parts for m in [re.match(r"pub fn (\w+)", p)] if m and m[1] in doors)
    row = [count(s) - door, door, count(open(f"{here}/rust/{n}.rs").read())]
    total = [a + b for a, b in zip(total, row)]
    print(n, *row, sep=",")
print("all", *total, sep=",")
print("rust/doors.rs", "", "", count(open(here + "/rust/doors.rs").read()), sep=",")
