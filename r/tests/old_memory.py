"""Does anything get to memory that is no longer its own? python3 -B tests/old_memory.py

The programs in `lists/old-memory*.txt` were written before there were any lists: LLP 0068.002. Each WRONG one has to be refused, with a word
from the reason that is written here, and each RIGHT one has to be accepted, and to run with nothing left over. An empty list is written `[]`
now, and not `Node[+]()`. Two programs were not even programs, and REPAIRS has what they say now. A third, 24, is one since `edit t, s: Tree` lends both."""
import re, subprocess as sp, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
OVER, TWO, SAME, BYTES = r"is over", r"two cannot own it", r"same thing|same list|while the arguments|may change while", r"only words can be"
WHY = {1: OVER, 2: OVER, 3: OVER, 4: OVER, 5: OVER, 6: OVER, 7: OVER, 8: SAME, 10: OVER, 11: OVER, 12: OVER, 13: OVER, 14: OVER, 15: TWO, 16: TWO, 17: OVER,
       18: TWO, 19: r"ends at `wait`", 20: BYTES, 21: OVER, 22: OVER, 23: OVER, 24: OVER, 25: BYTES, 26: BYTES}
REPAIRS = {19: ("\twait\n", "\twait 0\n"), 20: ("edit t as u8[16] = [0; 16]", "clear(edit t as u8[16])")}
FINE = {9}                                                  # wrong when it was written. Now such a number is worked out before anybody looks at the list, so it has to run like the right ones: LLP 0068.008
RUNS = {27, 28}                                             # one leaves nothing over, and one is stopped at the door: see `doors`
LAW = """
law it_runs(n: u32):
	if n > 9: return
	var t: Tree
	for i in 0..<n + 12: t.nodes.add(Node(id: 1, next: i % 12))
	t.names.add_all("abc")
	var w: Forest
	w.trees.add(copy(t))
	{}
"""


def programs():
    for name in ("old-memory.txt", "old-memory-2.txt"):
        first, *rest = (HERE / "lists" / name).read_text().split("-------- ")
        if name == "old-memory.txt":
            head = first.split("All begin with\n")[1]
        for x in rest:
            title, body = x.split("\n", 1)
            kind, n = title.split(":")[0].split()
            if kind == "WRONG" and int(n) in REPAIRS:
                was, now = REPAIRS[int(n)]
                assert body.count(was) == 1
                body = body.replace(was, now)
            yield "RIGHT" if int(n) in FINE else kind, int(n), title, head + re.sub(r"\w+\[\+\]\(\)", "[]", body)


def one(p):
    kind, n, title, text = p
    with tempfile.TemporaryDirectory() as d:
        ask = lambda t: (Path(d, "p.lsrr").write_text(t), sp.run([sys.executable, "-B", HERE.parent / "laser.py", "ask", "p.lsrr", "--seconds", "0.2"], cwd=d, capture_output=True, text=True))[1]
        if kind == "WRONG" and n not in RUNS:
            done = ask(text)
            said = [x for x in (done.stdout + done.stderr).split("\n") if x]
            ok = done.returncode and len(said) == 1 and re.search(WHY[n], said[0])
            return bool(ok), f"{title}\n    {' | '.join(said)[:300]}"
        if n == 28:
            return True, f"{title}\n    see the doors"
        if "fn f(" in text:
            line = text.split("fn f(")[-1].split("\n")[0]
            args = {"edit t: Tree": "edit t", "edit w: Forest": "edit w", "edit t: Tree, more: bool": "edit t, n % 2 == 0"}[line.split(")")[0]]
            call = f"{'let x = ' * ('-> u32' in line)}f({args})"
        else:
            call = "visit(edit t, 0, 3)"
        done = ask(text + LAW.format(call))
        return done.returncode == 0 and "not found" in done.stdout, f"{title}\n    {(done.stdout + done.stderr).strip()[:300]}"


def main():
    with ThreadPoolExecutor(6) as pool:
        got = list(pool.map(one, programs()))
    for ok, text in got:
        if not ok or "-v" in sys.argv:
            print("ok   " if ok else "WRONG", text)
    print(f"{sum(ok for ok, _ in got)} of {len(got)} as they should be")
    return not all(ok for ok, _ in got)


if __name__ == "__main__":
    sys.exit(main())
