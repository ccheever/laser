"""Each of these takes something out of views.lsrr, layouts.lsrr, undo.lsrr or bytes.lsrr, and asks if the rest can still be shown. It should not.
`python3 -B broken.py [views|layouts|undo|bytes|NAME OF ONE]`. LLP 0068.021."""
import re, subprocess as sp, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
TEXT = {k: (HERE / f"{k}.lsrr").read_text() for k in ("views", "layouts", "undo", "bytes")}
UNDO = TEXT["undo"]
LOGGED = "		if q.does == Does.Write: write(edit log, edit m, here, u32(y & 0xffffffff), p, safe_m[p])\n"
BACK = "			s = kept\n			return End(failed: true"
LOOP = UNDO[UNDO.index("		let n = log.len - 1\n"):UNDO.index("\nrecord End:")]
BARE = "		if q.does == Does.Write and {}: m[here] = u32(y & 0xffffffff)\n		else if q.does == Does.Write: write(edit log, edit m, here, u32(y & 0xffffffff), p, safe_m[p])\n"
ALL = "return LENGTH | STORAGE | ITEM"
WEAKER = [
    ("views", "a write leaves elements", "return ITEM  ", "return 0  ", "act"),
    ("views", "a poll leaves the address", "return STORAGE  ", "return 0  ", "act"),
    ("views", "taking a buffer leaves the length", ALL, "return STORAGE | ITEM", "act"),
    ("views", "taking a buffer leaves the address", ALL, "return LENGTH | ITEM", "act"),
    ("views", "taking a buffer leaves elements", ALL, "return LENGTH | STORAGE", "act"),
    ("views", "the length isn't looked at", "	if at >= k.count: return No.Outside", "	if at >= 4096: return No.Outside", "quick"),
    ("layouts", "a change isn't in the summary", "from: bit(a.from))", "from: 0)", "after"),
    ("layouts", "a put isn't in the summary", "Put: return Ends(names: bit(u32(a.name)), from: 0)", "Put: return Ends(names: 0, from: 0)", "after"),
    ("layouts", "the name isn't in the summary of a change", "Change: return Ends(names: bit(u32(a.name)),", "Change: return Ends(names: 0,", "after"),
    ("layouts", "a value isn't converted", "[put(b[0], as_(o, ls, to, name, x, 0)),", "[as_(o, ls, to, name, x, 0),", "change"),
    ("layouts", "nobody looks if the values fit", "not can(o, ls, a.to, a.name, a.value) or ", "", "after"),
    ("layouts", "nobody looks if a name gets lost", " or not all_there(ls[o.layout], ls[a.to], a.name)", "", "after"),
    ("layouts", "it reads the old slot whatever has ended", "	if e.from & bit(k.layout) != 0: return get(os[refs[k.ref]], ls, name)\n", "", "read"),
    ("bytes", "the last 16 aren't looked at", "	return u8x16(p[p.len - 16..+16]).most() < 128 ", "	return true ", "ascii"),
    ("bytes", "a short one isn't looked at", "	if a | b | c >= 128: return false\n", "", "up_to_3"),
    ("bytes", "it stores before it looks", "	if (a | b).most() >= 128: return false\n	out[at..+8] = a\n", "	out[at..+8] = a\n	if (a | b).most() >= 128: return false\n", "up_to_16"),
    ("bytes", "the first piece is stored twice", "	out[at + (n - 16)..+16] = b\n", "	out[at + (n - 16)..+16] = a\n", "up_to_32"),
    ("bytes", "nobody looks if there is room", " or at > out.len or out.len - at < n: return false", ": return false", "text_bytes"),
    ("bytes", "one of the fuel too few", "	if not store(text, edit out, at): return false\n	fuel -= u64(n) + 1\n", "	if not store(text, edit out, at): return false\n	fuel -= u64(n)\n", "text_bytes"),
    ("bytes", "the fuel is gone though it says no", "	if not store(text, edit out, at): return false\n	fuel -= u64(n) + 1\n", "	fuel -= u64(n) + 1\n	if not store(text, edit out, at): return false\n", "text_bytes"),
    ("undo", "a write of the caller isn't logged", LOGGED, BARE.format("not s.inside"), "run"),
    ("undo", "a write of the helper isn't logged", LOGGED, BARE.format("s.inside"), "run"),
    ("undo", "the log is undone from the front", LOOP, "		let e = log.remove(0)\n		m[e.at] = e.old\n", "undo"),
    ("undo", "one entry of the log is left out", LOOP, "		let e = log.pop() else: return\n		if log.len != 3: m[e.at] = e.old\n", "undo"),
    ("undo", "a register isn't put back", BACK, "			let r = s.v[2]\n			s = kept\n			s.v[2] = r\n			return End(failed: true", "run"),
    ("undo", "the fuel isn't put back", BACK, "			s = kept\n			s.fuel -= spent\n			return End(failed: true", "run"),
    ("undo", "the helper's frame isn't put back", BACK, "			let r = s.inside\n			s = kept\n			s.inside = r\n			return End(failed: true", "run"),
    ("undo", "it goes on at what was seen", "			place = k + 1\n", "			place = k\n", "run"),
    ("undo", "the log isn't emptied where something was seen", "			log.cut(0)\n", "", "run"),
    ("undo", "the registers aren't kept where something was seen", "			kept = s\n", "", "run"),
    ("undo", "what was spent is taken twice", "			spent = 0\n", "", "run"),
    ("undo", "nobody asks if there is fuel for all of it", "	if s.fuel < u64(path.len): return", "	if s.fuel == 0: return", "run"),
    ("undo", "nothing is undone", "			undo(edit log, edit m, p, safe_m[p])\n", "", "run")]


def tried(k):
    file, name, a, b, what = k
    if TEXT[file].count(a) != 1:
        return f"{file}: {name}: stands there {TEXT[file].count(a)} times"
    with tempfile.TemporaryDirectory() as d:
        Path(d, "u.lsrr").write_text(TEXT[file].replace(a, b))
        done = sp.run([sys.executable, "-B", HERE.parents[1] / "r/laser.py", "stops", "u.lsrr", what, "--seconds", "60", "--jobs", "2"], cwd=d, capture_output=True, text=True)
    why = [x for x in re.findall(r"^ +u\.lsrr:\d+: (.*)", done.stdout + done.stderr, re.M) if "no answer" not in x]
    return "" if done.returncode == 1 and why else f"{file}: {name}: " + ("still shown" if done.returncode == 0 else (done.stdout + done.stderr)[-200:])


if __name__ == "__main__":
    some = [k for k in WEAKER if not sys.argv[1:] or k[0] in sys.argv[1:] or k[1] in sys.argv[1:]]
    with ThreadPoolExecutor(4) as pool:
        bad = [x for x in pool.map(tried, some) if x]
    print(*bad, f"{len(some) - len(bad)} of {len(some)} are found out", sep="\n")
