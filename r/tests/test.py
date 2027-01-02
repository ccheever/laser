"""Everything the tool does, once: python3 -B tests/test.py [WORD…]. With words, only the jobs with one of them in the name.

Some tests are longer than what of them is here: `fast.py` and `check_blocks.py` with all their mistakes, `reads.py` and `print.py` with random
programs, `print.py --plant`, which shows what `print.py` finds, and `grows.py` in the same two ways."""
import ctypes, difflib, os, platform, random, re, shutil, subprocess as sp, sys, tempfile, traceback
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from loops import many

HERE = Path(__file__).resolve().parent
TOOL = HERE.parent / "laser.py"
sys.path.append(str(HERE.parent))
from joins import NO_SLP  # noqa: E402


def laser(*args, cwd=HERE, env={}):
    done = sp.run([sys.executable, "-B", TOOL, *map(str, args)], capture_output=True, text=True, cwd=cwd, env={**os.environ, **env})
    return done.returncode, done.stdout, done.stderr


def wrong(text):
    """A wrong program gets exactly the messages that are written next to its lines, and `build` doesn't break on it either."""
    want = sorted((i, w.rstrip()) for i, line in enumerate(text.split("\n"), 1) for w in line.split("//! ")[1:])
    with tempfile.TemporaryDirectory() as d:
        Path(d, "wrong.lsr").write_text(re.sub(r"//! .*", "", text))
        code, out, err = laser("ask", "wrong.lsr", cwd=d)
        broke = laser("build", "wrong.lsr", "-o", "wrong.c", cwd=d)[2]
    got = sorted((int(m[1]), m[2]) for m in re.finditer(r"wrong\.lsr:(\d+): (.*)", err))
    lines = text.split("\n")
    return "".join([f"  not said: {lines[i - 1]}\n" for i, w in want if (i, w) not in got] + [f"  said: {lines[i - 1].split('//!')[0].rstrip()}   //! {w}\n" for i, w in got if (i, w) not in want]
                   + ([] if code == 2 else [f"  it ended with {code}: {out}{err}\n"]) + [f"  build broke: {broke[-300:]}\n"] * ("Traceback" in broke))


def stops(name="stops.lsr", *more):
    """The prover lists exactly the checks that can fail."""
    text, more = (HERE / name).read_text(), more or ("--seconds", 60)        # this machine may be busy
    want = {(i, m[1]) for i, line in enumerate(text.split("\n"), 1) if (m := re.search(r"//! (.*)", line))}
    with tempfile.TemporaryDirectory() as d:                # nothing is known from before
        code, out, err = laser("stops", name, *more, env={"TMPDIR": d})
        again = laser("stops", name, *more, env={"TMPDIR": d})[1]
    got = {(int(m[1]), m[2]) for m in re.finditer(rf"^    {name}:(\d+): (.*)", out, re.M)}
    got = {(i, w.replace(" (or not: no answer in time)", "")) if (i, w.replace(" (or not: no answer in time)", "")) in want else (i, w) for i, w in got}
    got = {(i, next((x for k, x in want if k == i and w.startswith(x + ": ")), w)) for i, w in got}       # what helps there is in open.lsr
    bad = [f"  not said: line {i}: {w}\n" for i, w in sorted(want - got)] + [f"  said: line {i}: {w}\n" for i, w in sorted(got - want)]
    bad += [f"  {x}\n" for x in (out + err).splitlines() if "a mistake in the tool" in x]
    if code != 1 or again.split("\n")[:-2] != out.split("\n")[:-2] or "known from before" not in again:
        other = "\n".join(x for x in difflib.unified_diff(out.split("\n"), again.split("\n"), "first", "second", n=0, lineterm="") if x[:2] != "@@")
        bad.append(f"  it ended with {code}, and the second time it said something else:\n{other}\n{err}")
    return "".join(bad)


# What to run, how it ends, and what it says. Lines in between may say more.
ASK, TIME = "--seconds 0.3", r"\(\d.*\)"
COMMANDS = [
    ("ask handed.lsr", 1, ["both_is_two_loops: not found", "reads_is_two_loops: not found", "found_fails: not found", "wrong: the assert is false, handed.lsr:60"], []),
    ("check handed.lsr", 1, ["both_is_two_loops: proved", "reads_is_two_loops: proved", "found_fails: proved", "wrong: the assert is false, handed.lsr:60"], []),
    ("ask features.lsr", 0, ["faults: always", "words: always", "names_in_calls: ", "layout: ", "bytes_in_a_wait: ", "constants_go_round: "], ["false", "stop", "does not"]),
    ("ask lists.lsr", 1, ["pushes: ", "forests: ", "copies: ", "items: ", "cuts: ", "literal: always", "seven: the assert is false, lists.lsr:73", r"  xs = \[0, 0, 0, 0, 0, 0, 0\]", "lent: ", "its_own_length: not found", "strings: ", "short: ", "never_short: the assert is false"], ["left over", "does not"]),
    ("ask lists.lsr number_first through_a_call through_a_text gives_nothing absolute removes keeps_what_is_said", 0, ["number_first: not found", "through_a_call: always", "through_a_text: always", "gives_nothing: not found", "absolute: always", "removes: not found", "keeps_what_is_said: not found"], []),
    ("ask reals_laws.lsr", 1, ["halves: not found", "no_nan: the assert is false", "  a = nan\n  b = 0\n", "boxes2: not found", "whole_words: not found", "stops_for_half: the number does not fit", "  x = 0.5\n",
                                "big: no f64 is equal to this number", "  n = 0x20000000000001\n", "sums: the assert is false", "small: not found", "mean: the assert is false", *(f"{x}: not found" for x in (
                                "consts", "low_fits", "alike_parts", "zero_has_a_sign", "to_bytes", "halves_too", "short_forms", "a_word_and_back", "nearest_even", "known", "cut_to_a_word", "cut_grows")),
                                "cut_is_not_down: the assert is false", "  x = -0.5\n", "from_both_sides: not found", "three_tenths: always"], []),
    ("ask parted.lsr --seconds 0.3", 1, ["the_same: not found", "no_element: there is no such element", "no_sum: the result does not fit", "no_piece: there is no such piece", "no_sum_of_a_piece: the result does not fit",
                                          "no_long_piece: there is no such piece", "no_sum_of_a_long_piece: the result does not fit"], ["false"]),
    ("ask arms.lsr", 0, ["classes: always", *(f"{x}: not found" for x in ("with_a_sign", "up_to_the_last", "halves", "the_same_machine", "gives_nothing_back", "made_for_a_call", "kinds_in_memory", "counted_in_memory", "nobody_hides", "lanes_and_tries"))], []),
    ("check arms.lsr classes with_a_sign up_to_the_last halves gives_nothing_back made_for_a_call kinds_in_memory", 0, ["classes: proved", "with_a_sign: proved", "up_to_the_last: proved", "halves: proved", "gives_nothing_back: proved", "made_for_a_call: proved", "kinds_in_memory: proved", "10 of 10 functions proved to fail no check: "], []),
    ("ask each.lsr", 1, ["walks: ", "pushed: not found", "smaller: an element would not be as its record says, each.lsr:", "  not so: each.lsr:"], []),
    ("ask elements.lsr", 1, ["sorts: not found", "merges: not found", "counts: not found", "hex: not found", "runs: not found", "loses: this is not what it gives, elements.lsr:196 ", "  in lost, called at", "counts_too_many: this is not kept", "zeros: this is not what it gives, elements.lsr:200 ",
        r"  text = \[\]", "misses: this is not what it gives", "fills: this is not what it gives", "sorts_a_few: this is not what it gives", "  at element 1:\n  at element 0:"], []),
    ("ask fooled.lsr --seconds 0.3", 1, [f"l{i}: (the assert is false|this is not what it gives|an element would not be|this is called without what it needs)" for i in range(1, 19)] + ["l19: the assert is false"], ["not found", "left over"]),
    ("check in_part.lsr --in in_part --seconds 5", 0, ["never: not found in .* Open for every length, in mixed: nobody asked about it"], ["proved"]),
    ("check in_part.lsr --seconds 5", 0, ["never: not found in .* Open for every length, in mixed: "], ["nobody asked"]),
    ("check crowd.lsr one two three --seconds 5", 0, ["one: not found in ", "three: ", r"counted\[u32\], and 1 other copy: not found in \d", "all_keys\\[u8\\]: not found in "], ["not looked at", "u32_", "__", "std/"]),
    ("ask late.lsr", 1, [f"{x}: not found" for x in ("nested", "three_deep", "from_left_to_right", "and_after", "by_a_field", "with_a_dot", "only_words", "in_a_condition", "in_a_loop")] + ["nobody_sees_the_old_one: the assert is false"], []),
    ("ask crowd.lsr", 0, ["one: not found", "two: not found", "three: not found", "a_never_stops: not found", "b_never_stops: not found", "c_never_stops: not found"], []),
    ("ask rings.lsr one", 0, ["one: not found"], []),
    ("ask shares.lsr", 1, ["alone: not found", "twice_the_same_never_stops: the assert is false", "stays_never_stops: the assert is false", "into_never_stops: there is no such element, shares.lsr:17 "], []),
    ("ask ../../one/control/ring/ring.lsr", 0, ["in_order: not found", "full: always", "counts: not found", "put_never_stops: not found", "take_never_stops: not found"], []),
    ("ask repaired.lsr", 0, [f"{x}: always" for x in ("the_last_kid", "called_once", "cleared", "pieces_of_4", "no_sign", "minus_half", "table_", "minus_zero", "without_the_minus", "hash_of_lists", "lanes_wait", "opens", "same_kids", "own_letter", "first_place", "hash_of_a_fault", "to_its_length")], ["false", "stop"]),
    ("ask elses.lsr", 0, ["value_index: not found", "value_list: not found", "write_piece: not found", "ways_out: not found"], ["false", "stop", "is not"]),
    ("stops open.lsr", 1, [r"    open.lsr:9: two names for one place, and one may change it: m\[0..<51\] and m\[50..<100\], which two is given. `let ok = two\(…\) else: …` says what happens then", "    open.lsr:18: may go on for ever: nothing in it is seen to go up in every turn, or down in every turn", "2 of 4 functions fail no check"], ["halves_or_not:"]),
    ("stops elses.lsr", 1, ["elses.lsr:13 inner: 1 of 3 checks may fail", "    elses.lsr:13: there is no such element", r"\d+ of \d+ functions fail no check"], ["may stop"]),
    ("stops line_proofs.lsr", 1, [r"line_proofs.lsr:\d+ without: 1 of 2 checks may fail", "7 of 8 functions fail no check"], ["after_room", "after_left", "all:"]),
    ("ask tasks.lsr", 1, ["right: not found", *(f"{x}: the assert is false" for x in ("lost", "left_there", "not_in_order", "nobody_begins", "sold_twice", "late_answers", "one_is_missing", "full_circle"))], []),
    ("ask once.lsr", 0, ["sums: not found", "begins: not found", "rowed: not found"], []),
    ("ask within.lsr", 0, ["ways_out: not found", "in_arms: not found", "blocks: not found"], []),
    ("check within.lsr ways_out in_arms blocks", 0, ["ways_out: proved", "in_arms: proved", "blocks: proved"], []),
    ("ask twice.lsr", 0, ["two_of_a_kind: "], ["false", "stop"]),
    ("ask apart.lsr", 1, ["pieces_never_meet: two names for one place, and one may change it, apart.lsr:14 ", "  i = 0", "  j = 0", "rows_never_meet: two names for one place", "one_of_two: two names for one place", "one_of_two_by_name: two names for one place",
                            "a_part_of_the_same_row: two names for one place"], []),
    ("ask facts.lsr", 1, ["without_what_it_needs: this is called without what it needs, facts.lsr:3 ", "  in tenth, called at facts.lsr:21", "not_what_it_gives: this is not what it gives, facts.lsr:6 ",
                           "not_what_it_leaves: this is not what it gives, facts.lsr:9 ", "not_kept: this is not kept, facts.lsr:16 ", "  n = 5"], []),
    ("ask answers.lsr --prove 4", 1, [
        "sums_fit: the result does not fit, answers.lsr:4 " + TIME, r"  xs = \[\d+, \d+\]$", "  in total, called at answers.lsr:11", "clamps: not found in", r"small_ones: always \(all 512 cases",
        "rare: not found in", "picks: not found in", "ends: has not ended after 67 million steps, answers.lsr:17 ", "  n = 6", "deep: goes more than 16,384 calls deep, answers.lsr:20 ", "  n = 16384", "  in down, called at answers.lsr:20, again and again", 
        "sums_fit: the result does not fit, answers.lsr:4, found by the prover", "clamps: always " + TIME, "small_ones: always", "rare: the assert is false, answers.lsr:14, found by the prover", "  x = ", "  y = ", "picks: always",
        "ends: the prover sees no end to a loop", "deep: the prover sees no end to a loop"], []),
    ("ask answers.lsr clamps --blocks", 0, ["clamps: not found in", "3 of . blocks reached. Never: answers.lsr:3 answers.lsr:4"], ["picks"]),
    ("ask answers.lsr clamps nothing", 2, ["there is no law nothing"], ["not found"]),
    ("ask newer.lsr --old older.lsr --prove 4", 1, ["half_as_before: the assert is false", "  n = 1", "  result: 0 before, 1 now", "next_as_before: not found", "throw_as_before: ", "first: not compared, because what goes in or comes out has changed", "half_as_before: .*, found by the prover", "next_as_before: always"], ["same_as_before", "swap_as_before", "split_as_before", "throw_as_before: the assert"]),
    ("ask newer.lsr split_as_before --old older.lsr", 1, ["split_as_before: the assert is false", "  result: .* before, .* now"], []),
    ("ask unset.lsr --prove 4", 1, ["only_what_was_set: not found", "cleared: not found", "reads_too_far: the assert is false", "  only if memory that is unset holds something", "starts_at_zero: the assert is false",
                                     "  only if memory", "only_what_was_set: always", "cleared: always", "reads_too_far: .*, found by the prover", "  only if memory"], []),
    ("ask junk.lsr --prove 4", 1, ["only_this_is_unset: the assert is false", "  only if memory", "only_this_is_unset: .*, found by the prover", "  only if memory"], []),
    ("ask hello.lsr", 0, ["c_answers: not found"], []),
    ("stops caught/rows_of_gigabytes.lsr", 1, ["    rows_of_gigabytes.lsr:27: there is no such element", "Shown: arithmetic 12 of 12, places in lists 16 of 19", "7 of 9 functions fail no check"], ["a mistake in the tool", "cannot be asked"]),
    ("stops hello.lsr", 1, ["hello.lsr:.* main: ", "    hello.lsr:.*: takes 1.9 MB of stack"], []),
    ("doubt answers.lsr clamps picks --in answers", 0, ["Nothing gets here:", "answers.lsr:4: for i in", "No law notices:", "answers.lsr:7: if x > most", "    > is read as >=, or this is always so", r"2 of \d+ small mistakes are noticed"], []),
    ("doubt answers.lsr middles --in answers", 0, ["No law notices:", "answers.lsr:22: fn middle", " .*x and most are swapped"], []),
    ("doubt answers.lsr clamps ends --in answers", 2, ["answers.lsr: nothing was planted yet, and ends: has not ended after 67 million steps", "  n = 6"], []),
    ("run hello.lsr", 7, ["hello", "not reached"], []),
    ("run hello.lsr", 250, ["hello", "stopped: the result does not fit, hello.lsr:9"], ["not reached"]),
    ("run answers.lsr", 2, ["there is no `main` here"], []),
    ("ask kinds.lsr --blocks", 1, ["stacks: not found", "pairs: not found", "many_times: not found", "kinds: not found", "names_of_its_own: always", r"too_far: this is called without what it needs, kinds.lsr:23 ", r"  xs = \[\]", r"  in top\[u32\], called at kinds.lsr:\d+", r"\d+ of \d+ blocks reached"], ["__", "std"]),
    ("ask kinds.lsr --old kinds_older.lsr", 1, [r"largest\[Pair\[u32, u8\], seconds\]_as_before: the assert is false", r"  xs = \[Pair\[u32, u8\]\(first: ", "  result: 1 before, 0 now", r"largest\[u32, itself_\]_as_before: the assert is false"], ["__", "push"]),
    ("ask kinds.lsr largest_as_before --old kinds_older.lsr --prove 3", 1, [r"largest\[Pair", r"largest\[u32, itself_\]_as_before", r"largest\[u32, itself_\]_as_before: the assert is false, kinds.lsr:26, found by the prover"], ["__"]),
    ("doubt kinds.lsr stacks pairs --in kinds", 0, ["Nothing gets here:", "No law notices:", r"\d+ of \d+ small mistakes are noticed"], ["__", "map.lsr", "a is read as"]),
    ("run kinds.lsr", 5, [], ["stopped"]),
    ("ask counted.lsr", 0, ["both_change: not found", "characters: always", "lengths: always", "first_and_last: not found", "last_of_others: not found"], ["false", "stopped"]),
    ("stops counted.lsr", 0, ["9 of 9 functions fail no check"], []),
    ("check counted.lsr", 0, ["both_change: proved", "lengths: proved", "first_and_last: proved", "last_of_others: proved", "9 of 9 functions proved"], []),
    ("run states.lsr", 0, [], ["stopped"]),
    *((f"ask ../std/laws/{x}_laws.lsr", 0, [f"{law}: "], ["false", "stop", "is not"]) for x, law in (("map", "like_a_list"), ("sort", "numbers"), ("text", "words"), ("pool", "strangers"), ("line", "in_order"), ("bits", "like_a_row"), ("heap", "comes_out_sorted"), ("floats", "nearest_where_it_counts"))),
]


def command(args, code, lines, never):
    got, out, err = laser(*args.split(), *(ASK.split() if args[:3] in ("ask", "dou") else []), env={"TRIES": "3"} if code == 250 else {})
    text, at, bad = out + err, 0, [f"  it ended with {got}, not {code}\n"] if got != code else []
    for line in lines:                                      # in this order
        m = re.compile("^" + line, re.M).search(text, at)
        if not m:
            return "".join(bad) + f"  not said, or not in this order: {line}\n" + re.sub("^", "  | ", text, flags=re.M) + "\n"
        at = m.end()
    return "".join(bad + [f"  should not say: {x}\n" for x in never if re.search(x, text)])


# A caller in another language, with a door that checks what it is given. A stop ends the whole process.
CALLER = """
import ctypes as c, sys
total = c.CDLL(sys.argv[1]).total
room, xs = (c.c_uint64 * 4)(), (c.c_uint32 * 3)(1, 2, 0xffffffff)
at = lambda x, n=0: c.byref(x, n)
print(total(at(room), xs, 3), room[0], total(at(room), xs, 0), flush=True)
raw = (c.c_uint8 * 64)()
raw[1:13] = bytes(xs)
print(total(at(raw, 33), at(raw, 1), 3), int.from_bytes(bytes(raw[33:41]), "little"), flush=True)     # nothing has to be aligned
seen, shade = c.CDLL(sys.argv[1]).seen, c.CDLL(sys.argv[1]).shade
seen.restype = c.c_uint64
print(seen(at((c.c_uint64 * 2)()), 1, 2), shade(7), shade(9), flush=True)
if sys.argv[2] == "case": shade(5)
if sys.argv[2] == "null": total(None, xs, 3)
if sys.argv[2] == "overlap": total(at(xs), xs, 3)
"""


def doors():
    bad = ""
    with tempfile.TemporaryDirectory() as d:
        code, out, err = laser("build", "doors.lsr", "-o", Path(d, "doors.dylib"))
        if code:
            return f"  it does not build: {out}{err}\n"
        laser("build", "doors.lsr", "-o", Path(d, "plain.c"))
        sp.run(["clang", "-w", "-O3", *NO_SLP, "-shared", "-fPIC", "-o", Path(d, "plain.dylib"), Path(d, "plain.c")])        # as somebody else would
        for lib, way in ("doors", "well"), ("plain", "well"), ("doors", "null"), ("doors", "overlap"), ("doors", "case"):
            done = sp.run([sys.executable, "-c", CALLER, Path(d, lib + ".dylib"), way], capture_output=True, text=True)
            ends, says = (0, "") if way == "well" else (-6, "stopped: C handed over something wrong: " + {"null": "a null", "overlap": "two things that overlap", "case": "a number that is no case"}[way])
            if done.returncode != ends or done.stdout != "0 4294967298 1\n0 4294967298\n2 7 9\n" or says not in done.stderr:
                bad += f"  {lib}, {way}: ended with {done.returncode}, said {done.stdout!r} and {done.stderr!r}\n"
        if sys.platform == "darwin":                        # here Clang can write for the other processor as well
            bad += sp.run(["clang", "-w", "-arch", "x86_64", "-c", "-o", Path(d, "other.o"), Path(d, "plain.c")], capture_output=True, text=True).stderr
        if "goto *" not in Path(d, "plain.c").read_text():
            bad += "  no loop jumps from arm to arm\n"
        bad += laser("build", "doors.lsr", "-o", Path(d, "doors.o"))[2]       # an object that another program takes in, and no library
        Path(d, "main.c").write_text("unsigned total(unsigned long long *, const unsigned *, unsigned); int main(void) { unsigned long long sum = 0; unsigned xs[3] = {1, 2, 4}; total(&sum, xs, 3); return (int)sum; }")
        done = sp.run(["clang", "-w", "-o", Path(d, "main"), Path(d, "main.c"), Path(d, "doors.o")], capture_output=True, text=True)
        code = done.returncode or sp.run([Path(d, "main")], capture_output=True).returncode
        bad += "" if code == 7 else f"  linked into C it gives {code}, and not 7: {done.stderr}\n"
        head = Path(d, "doors.o").read_bytes()[:20]         # 1 is an object, for Mach-O and for ELF. Clang links a library with that name, too
        bad += "" if head[16 if head[:4] == b"\x7fELF" else 12] == 1 else "  doors.o is no object\n"
        texts = [laser("build", "doors.lsr", "-o", Path(d, "doors.c"), env={"PYTHONHASHSEED": n}) and Path(d, "doors.c").read_text() for n in "12"]
        if "total" not in texts[0] or texts[0] != texts[1]:
            bad += "  there is no `total` in the C, or the same program gives other C the next time\n"
    return bad


HOLDER = """
import ctypes as c, sys
lib = c.CDLL(sys.argv[1])
t, s, node = (c.c_uint8 * 48)(), (c.c_uint8 * 48)(), (c.c_uint32 * 2)(77, 0)
for i in range(1000): lib.put(t, i, b"abc", 3)
lib.put(s, 5, b"", 0)
at = lambda x: c.cast(c.c_void_p(int.from_bytes(bytes(x[:8]), "little")), c.POINTER(c.c_uint32))
print(lib.sum(t), lib.drop_last(t), lib.sum(t), lib.sum(s), lib.first_after(t, node, 1), flush=True)
lib.swap(t, s)
print(lib.sum(t), lib.sum(s), flush=True)
if sys.argv[2] == "view": lib.first_after(s, at(s), 1)
if sys.argv[2] == "text": lib.put(s, 1, c.cast(at(s), c.POINTER(c.c_uint8)), 3)
if sys.argv[2] == "twice": lib.swap(s, s)
if sys.argv[2] == "same": lib.swap(s, (c.c_uint8 * 48)(*s))
lib.end_Tree(t), lib.end_Tree(s), lib.end_Tree(s), lib.end_Tree(None)
print(sum(t), sum(s), lib.sum(s))
"""


def holder():
    """C holds a tree without knowing what is in it. A view into the tree does not get in beside it, and what is ended is empty."""
    bad = ""
    with tempfile.TemporaryDirectory() as d:
        code, out, err = laser("build", "tree.lsr", "-o", Path(d, "tree.dylib"))
        if code:
            return f"  it does not build: {out}{err}\n"
        for way in "well", "view", "text", "twice", "same":
            done = sp.run([sys.executable, "-c", HOLDER, Path(d, "tree.dylib"), way], capture_output=True, text=True)
            want = "499500 999 498501 5 77\n5 498502\n" + "0 0 0\n" * (way == "well")
            if done.returncode != (0 if way == "well" else -6) or done.stdout != want or way != "well" and "stopped: C handed over something wrong" not in done.stderr:
                bad += f"  {way}: ended with {done.returncode}, said {done.stdout!r} and {done.stderr!r}\n"
    return bad


def rows():
    """Which loops Clang may make vectors of: `rows.lsr` says it of each. One that is held for nothing takes several times as long, and no answer shows that."""
    with tempfile.TemporaryDirectory() as d:
        code, _, err = laser("build", "rows.lsr", "-o", Path(d, "rows.c"))
        text, bad = Path(d, "rows.c").read_text() if not code else "", err if code else ""
        for name in re.findall(r"(?m)^pub fn (\w+)", (HERE / "rows.lsr").read_text()):
            body = text[text.index(f" f_{name}(", text.index(f" f_{name}(") + 1):].partition("\n}\n")[0]
            got = "held" if "own_" not in body else "asked" if "SUMS &&" in body else "free"
            bad += f"  {name} is {got}\n" * (not name.endswith(got))
        return bad


def seen():
    """`show` counts a loop, its checks, and how often each of them ran. With many turns at a time, few of them do."""
    bad, call = "" if "doors.lsr:7: what it keeps from turn to turn is not just sums" in laser("show", "doors.lsr")[1] else "  a loop that keeps other things does not stay as it is\n", "import ctypes as c, sys; lib = c.CDLL(sys.argv[1]); lib.total((c.c_uint32 * 9)(), 9); lib.count_from_here(); lib.total((c.c_uint32 * 1000)(), 1000)"
    for args, lines, never, *env in [
        ([], [r"total: .*calls own_\w+, 3 checks left", r"own_\w+: .* on vectors, no checks left", "  a loop at seen.lsr:4: .* on vectors, no checks left"], ["Loops that stay as they were written:"]),
        (["--ran", f"{sys.executable} -c '{call}' {{}}"], [r"\d\d\d instructions ran, and 9 checks among them"], []),
        ([], [r"total: \d+ instructions, 3 checks left", "  a loop at seen.lsr:4: .* 1 check left", "    may stop at seen.lsr:4: the result does not fit", "fill: ", "  a loop at seen.lsr:7 .* no checks left"], ["cold", "stops", "own_", "on vectors"], "plain"),
        (["total", "half"], ["seen.lsr:2 +pub fn total", "seen.lsr:4 .*for i in", "LBB", "      ldr ", "half is not there by itself"], ["fill"]),
        (["--ran", f"{sys.executable} -c '{call}' {{}}"], [r"[\d,]+ instructions ran, and 1,00\d checks among them", "In functions:", r" +[\d,]+ +\d+.\d%  total", "Checks:", r" +1,000 .*  seen.lsr:4: the result does not fit"], ["fill"], "plain"),
        (["--ran", "true"], ["the command did not use the library"], ["In functions"]),
    ]:
        code, out, err = laser("show", "seen.lsr", *args, env={"LASER_TURNS": "1"} if env else {})
        text, at = out + err, 0
        for line in lines:
            m = re.compile("^" + line, re.M).search(text, at)
            if not m:
                bad += f"  not said, or not in this order: {line}\n" + re.sub("^", "  | ", text, flags=re.M) + "\n"
                break
            at = m.end()
        bad += "".join(f"  should not say: {x}\n" for x in never if x in text)
    return bad


def loops():
    """Loops that take many turns at a time, or jump from arm to arm, do what they do as they were written, and there are enough of
    them to tell."""
    bad, (_, quick, calls, stopped, done, undone, jumps) = many(0, 12)       # fewer have too few jumps
    bad += many(5108, 5109)[0] + many(20655, 20656)[0]      # reads an element behind the one it changes, and does nothing with it. And a record made of its own old parts
    return bad + ("" if quick > 80 and calls > 50_000 and calls / 2 > stopped > 10_000 and done > 30_000 and undone > 5_000 and jumps > 15 else f"  it hardly tries anything: {quick, calls, stopped, done, undone, jumps}\n")


def every_size():
    """What is known of functions for many types, for lists of every length too, is the same as of those that somebody wrote for one type."""
    text = (HERE / "every_size.lsr").read_text()
    by_hand = re.sub(r"\bK\b", "u32", re.sub(r"\b(Row|Table)\[(?:K|u32)\]", r"\1", text))
    known = lambda said: sorted(re.sub(r"\[u32\]|\(\d.*?\)", "", re.sub(r"no check: (.*?)\.", lambda m: " ".join(sorted(re.sub(r"\[u32\]|,", "", m[1]).split())), said)).splitlines())
    bad = ""
    with tempfile.TemporaryDirectory() as d:
        for what in "check", "stops":
            got = []
            for x in text, by_hand:
                Path(d, "every_size.lsr").write_text(x)
                got.append(laser(what, Path(d, "every_size.lsr"), "--seconds", 60))
            (code, out, err), (code2, out2, err2) = got
            if (code, known(out)) != (code2, known(out2)) or code != 1 or "put[u32]" not in out + "put[u32]" * (what == "stops") or "u32" in out2.replace("Table(", "") and what == "stops":
                bad += f"  {what} for many types: {code} {out}{err}  by hand: {code2} {out2}{err2}"
            if what == "check" and out.count(": proved") != 3:
                bad += f"  three laws hold for every length: {out}"
    return bad


def led():
    """Loops that call functions for many types do what those do, in blocks that somebody wrote and in those that the compiler writes, and only a block that does something else stays at home."""
    text, u8, u16, u32 = (HERE / "led.lsr").read_text(), ctypes.c_uint8, ctypes.c_uint16, ctypes.c_uint32
    with tempfile.TemporaryDirectory() as d:
        block, find = re.search(r"^fast find 16:\n(?:\t.*\n)*", text, re.M)[0], "fn find(xs: T[], k: T) -> u32:\n\tfor i in 0..<xs.len:\n\t\tif xs[i] == k: return i\n\treturn xs.len\n"
        for first, then in (block, find), (find, block):    # one for many types has none itself
            Path(d, "many.lsr").write_text(f"{first}{then}law there(xs: u8[], k: u8): assert find(xs, k) <= xs.len\n")
            asked, built = laser("ask", Path(d, "many.lsr")), laser("build", Path(d, "many.lsr"), "-o", Path(d, "many.dylib"))
            if asked[0] or "there: not found" not in asked[1] or not re.search(r"no function find that this could be a block for\. It is for many types", built[2]):
                return f"  a block for many types: {asked} {built}"
        out, c = Path(d, "led.dylib"), Path(d, "led.c")
        done = [sp.run([sys.executable, "-B", HERE.parent / "laser.py", "build", HERE / "led.lsr", "-o", x], capture_output=True, text=True) for x in (out, c)]
        if any(x.returncode for x in done) or re.findall(r" (\w+): the plain loop ships", done[0].stderr) != ["find_wrongly"]:
            return f"  {done[0].stderr}{done[1].stderr}"
        bad, code, lib, r = "", c.read_text(), ctypes.CDLL(str(out)), random.Random(5)
        for name in re.findall(r"^pub fn (\w+)\(edit", text, re.M):
            if "own_" not in re.search(rf"^[^\n;]*\bf_{name}\([^;\n]*\{{\n.*?^\}}", code, re.M | re.S)[0]:
                bad += f"  {name} has no blocks of turns\n"
        want = {"tops": max, "tops_by_dot": max, "deep": max, "sums": lambda a, b: a + b, "rests": lambda a, b: a - b, "pairs": lambda a, b: b - a}
        for n in [*range(40), 200]:
            for name, t in ("find", u8), ("find_by_dot", u16), ("find_wrongly", u8):
                xs = [r.randrange(1, 256 ** ctypes.sizeof(t)) for _ in range(n)]
                k = r.choice(xs) if xs and n % 4 else 0
                if getattr(lib, name)((t * n)(*xs), n, t(k)) != (xs.index(k) if k in xs else n):
                    bad += f"  {name} with {n} elements\n"
            for name, f in want.items():
                t = u16 if "dot" in name else u32
                pairs = sorted((r.randrange(1 << 15), r.randrange(1 << 15)) for _ in range(n))
                pairs = [tuple(sorted(p, reverse=name == "rests")) if name in ("rests", "pairs") else p for p in pairs]
                to, xs, ys = (t * n)(), (t * n)(*(a for a, _ in pairs)), (t * n)(*(b for _, b in pairs))
                getattr(lib, name)(to, n, xs, n, ys, n)
                if list(to) != [f(a, b) for a, b in pairs]:
                    bad += f"  {name} with {n} elements\n"
        return bad


def unproved():
    """Without a yes from the checker a loop ships as it was written: if nobody has built it, if it breaks, or if it says yes to another loop. One line says so if it isn't built, the first time, and nothing otherwise."""
    text, bad, plain = "pub fn total(xs: u32[]) -> u64:\n\tvar sum: u64 = 0\n\tfor x in xs: sum += x\n\treturn sum\n", "", None
    for how, tool in ("asked not to", 0), ("not built", None), ("breaks", "exit 3"), ("says nothing", "cat > /dev/null"), ("another loop", "cat > /dev/null; echo yes own_0 1; echo return 7"), ("as it is", 0):
        with tempfile.TemporaryDirectory() as d:
            r, call = Path(d, "r"), "import ctypes as c, sys; f = c.CDLL(sys.argv[1]).total; f.restype = c.c_uint64; print(f((c.c_uint32 * 999)(*range(999)), 999))"
            shutil.copytree(HERE.parent, r, ignore=lambda _, names: [n for n in names if n in (".lake", "__pycache__", "tests")])
            Path(d, "sums.lsr").write_text(text)
            to = r / "blocks/.lake/build/bin/blocks"
            if tool is not None:
                to.parent.mkdir(parents=True)
                shutil.copy(HERE.parent / "blocks/.lake/build/bin/blocks", to) if tool == 0 else to.write_text(f"#!/bin/sh\n{tool}\n")
                to.chmod(0o755)
            env = {**os.environ, "TMPDIR": d, "LASER_TURNS": "1" if how == "asked not to" else "0"}
            for name in "sums.c", "sums.dylib":
                done = sp.run([sys.executable, "-B", r / "laser.py", "build", "sums.lsr", "-o", name], capture_output=True, text=True, cwd=d, env=env)
                said = done.stderr.startswith("1 loop may do one turn at a time") and done.stderr.count("\n") == 1 if (how, name) == ("not built", "sums.c") else not done.stderr
                bad += f"  {how}: it says {done.returncode} {done.stdout}{done.stderr}\n" * bool(done.returncode or done.stdout or not said)
            if bad:
                return bad
            got = sp.run([sys.executable, "-c", call, Path(d, "sums.dylib")], capture_output=True, text=True).stdout
            does = re.search(r"noinline, preserve_most\)\)\s+i64 own_", Path(d, "sums.c").read_text()) is not None
            bad += f"  {how}: {got}\n" * (got != "498501\n") + f"  {how}: there {'are' if does else 'are no'} turns at a time\n" * (does != (how == "as it is"))
            if how == "as it is":                           # one from before this compiler would say yes to too much, and print C that some Clangs get wrong
                to.write_bytes(to.read_bytes().replace(b"only reads there", b"only raeds there"))
                Path(d, "old.lsr").write_text("fn total(xs: u64[]) -> u64:\n\tvar n: u64\n\tfor i in 0..<xs.len: n +%= xs[i]\n\treturn n\nfast total 2: n +%= u64x2(xs[i..+2]).sum()\npub fn all(xs: u64[]) -> u64: return total(xs)\n")
                done = sp.run([sys.executable, "-B", r / "laser.py", "build", "old.lsr", "-o", "old.c"], capture_output=True, text=True, cwd=d, env=env)
                bad += f"  an old checker: it says {done.returncode} {done.stdout}{done.stderr}\n" * ("older than this compiler" not in done.stderr)
    return bad


def beside():
    """A mistake in a loop that has a block is told of, though the checker meets it first."""
    with tempfile.TemporaryDirectory() as d:
        bad = ""
        for how in "16:\n\tto[i] = Dot(r: 1, g: 2)\n", "16 arm64:\n\tldr v0.q, [to], #16\n":
            Path(d, "bad.lsr").write_text("record Dot: r, g: u8\npub fn copy(edit to: Dot[]):\n\tfor i in 0..<to.len:\n\t\tto[i] = Dot(q: 1, g: 2)\nfast copy " + how)
            code, out, err = laser("build", "bad.lsr", "-o", "bad.c", cwd=d)
            bad += "" if code == 2 and "bad.lsr:4: Dot has no q" in err and "Traceback" not in err else f"  it ended with {code}: {out}{err}\n"
    return bad


def guide():
    """The programs in the guide do what it says."""
    parts = {f: re.findall(r"^```(\w*)\n(.*?)^```$", (HERE.parent / f).read_text(), re.S | re.M) for f in ("README.md", "guide/proofs.md", "guide/blocks.md", "guide/types.md", "guide/changing.md")}
    page, place, tree = [x for tag, x in parts["README.md"] if not tag]
    [mean] = [x for tag, x in parts["guide/types.md"] if not tag]
    _, longer, sorting, doc, laws = [x for tag, x in parts["guide/proofs.md"] if not tag]
    block, fast = [x for tag, x in parts["guide/blocks.md"] if not tag]
    assert place == longer, "README.md and guide/proofs.md begin with the same example"
    whole = [x for f in ("README.md", "guide/types.md", "guide/changing.md") for tag, x in parts[f] if tag == "lsr"]
    with tempfile.TemporaryDirectory() as d:
        Path(d, "model.lsr").write_text("const NOTHING = 0\n")
        Path(d, "page.lsr").write_text(page)
        Path(d, "tree.lsr").write_text(tree)
        Path(d, "place.lsr").write_text(place)
        Path(d, "sorting.lsr").write_text(sorting)
        Path(d, "mean.lsr").write_text(mean)
        got = [laser("ask", f"{n}.lsr", *ASK.split(), cwd=d) for n in ("page", "tree", "mean")] + [laser("stops", "place.lsr", cwd=d), laser("stops", "sorting.lsr", "--seconds", 100, cwd=d)]
        Path(d, "laws.lsr").write_text("record Row:\n\tkey: u64\n\tvalue: u32\nrecord Table: rows: Row[+]\n" + laws)
        code, out, err = laser("check", "laws.lsr", "--seconds", 60, cwd=d)
        got.append((code or "what_is_added_counts: proved" not in out or "2 of 2 functions" not in out, out, err))
        Path(d, "fast.lsr").write_text(fast)
        got.append(laser("same", "fast.lsr", cwd=d))
        for i, x in enumerate(whole):                       # each of these is a whole program
            Path(d, f"whole{i}.lsr").write_text(x)
            got.append(laser("ask", f"whole{i}.lsr", *ASK.split(), cwd=d))
        Path(d, "block.lsr").write_text(block)
        code, out, err = laser("build", "block.lsr", "-o", "block.c", cwd=d)
        got.append((code or "loop_find" not in Path(d, "block.c").read_text(), "not found", out + err))      # `build` says nothing if all is well
    return "".join(f"  {out}{err}\n" for code, out, err in got if code or not re.search("not found|always|1 of 1 functions|2 of 2 functions|1 of 1 fast bodies look the same", out))


def late_and_hidden():
    """An answer that came too late for one call isn't kept for good because another call has one. And a loop gets its blocks, though its names hide constants of what it calls."""
    with tempfile.TemporaryDirectory() as d:
        Path(d, "late.lsr").write_text("""fn less(n: u32, a: u32, b: u32) -> u32:
	let x = a & 254
	let y = b & 254
	return n - 1 if (x +% y) *% (x +% y) == x *% x +% 2 *% x *% y +% y *% y and n > 0 else n
fn f(n: u32, a: u32, b: u32) -> u32:
	needs n <= 500
	if n == 0: return 0
	let c = f(n - 1, a, b)
	return c +% f(less(n, a, b), a, b)
pub fn go(a: u32, b: u32) -> u32: return f(400, a, b)
""")
        env = {"LASER_CACHE": str(Path(d, "cache"))}
        laser("stops", "late.lsr", "--seconds", 1, cwd=d, env=env)
        code, out, err = laser("stops", "late.lsr", "--seconds", 100, cwd=d, env=env)
        bad = "" if "3 of 3 functions" in out else f"  with more time it still says: {out}{err}\n"
        code, out, err = laser("build", "arms.lsr", "-o", Path(d, "arms.c"))
        body = re.search(r"^static u32 f_hides\([^;]*?\{\n.*?^\}", Path(d, "arms.c").read_text(), re.M | re.S)
        return bad + ("" if body and "own_" in body[0] else f"  `hides` has no blocks: {body and body[0]}{out}{err}\n")


def stack_of_a_ring():
    """How deep a ring goes isn't what a constant says that is only called like one of its own names. And if nobody could ask, nobody says how much stack it takes."""
    with tempfile.TemporaryDirectory() as d:
        Path(d, "named.lsr").write_text("""const M = 1
fn f(text: u8[], left, M: u32) -> u32:
	needs left <= M
	needs left <= 1000
	if left == 0 or left >= text.len: return 1
	var buf: u64[100]
	for i in 0..<100: buf[i] = u64(text[(left + i) % text.len]) +% left
	let r = f(text, left - 1, M)
	return r +% u32(buf[r % 100] & 0xff)
pub fn go(text: u8[], n: u32) -> u32: return f(text, n, n) if n <= 1000 else 0
""")
        Path(d, "endless.lsr").write_text("""record Two:
	a, b: u32[2]
fn next(edit k: u32) -> u32:
	k +%= 1
	return k & 1
fn round(edit t: Two, edit k: u32) -> u32:
	var many: u64[50]
	many[k % 50] = 7
	(t as u32[])[next(edit k)] = 9
	return round(edit t, edit k) +% u32(many[k % 50] & 0xff)
pub fn go(edit t: Two, edit k: u32) -> u32: return round(edit t, edit k)
""")
        named, endless = ("".join(laser("stops", f"{n}.lsr", "--seconds", 60, cwd=d)[1:]) for n in ("named", "endless"))
    return ("" if "0.8 MB of stack" in named else f"  1001 calls take more than this: {named}\n") + ("" if "cannot be asked" in endless and " KB" not in endless and "Stack: go may go deeper than 1000 calls, through round at endless.lsr:6" in endless else f"  nobody knows this: {endless}\n")


def same_of_a_sum():
    """A faster body that takes a case of a sum, which is a word of one byte there: the right one looks the same, and the wrong one doesn't."""
    bad = ""
    with tempfile.TemporaryDirectory() as d:
        for c, says in (3, "1 of 1 fast bodies look the same"), (4, "0 of 1 fast bodies look the same"):
            Path(d, "it.lsr").write_text(f"""sum What: Name, Number, Call, Block
fn how_many(xs: u8[], w: What) -> u32:
	var n: u32
	for x in xs:
		if x == (3 if w == What.Block else 9): n +%= 1
	return n
fast how_many:
	let c: u8 = {c} if w == What.Block else 9
	var n, i: u32
	while i < xs.len:
		if xs[i] == c: n +%= 1
		i += 1
	return n
""")
            code, out, err = laser("same", "it.lsr", cwd=d)
            bad += "" if says in out else f"  with {c} it doesn't say `{says}`: {out}{err}\n"
    return bad


def built_kinds():
    """What C and JavaScript see of a file with functions for many types is ordinary, also in several C files."""
    bad, call = "", "import ctypes as c, sys; lib = c.CDLL(sys.argv[1]); xs = (c.c_uint32 * 6)(4, 9, 4, 1, 9, 4); ys = (c.c_uint64 * 300)(*(7 * i % 300 for i in range(300))); lib.in_order(ys, 300); print(lib.how_many_kinds(xs, 6), lib.best_of(xs, 6), list(ys) == list(range(300)))"
    with tempfile.TemporaryDirectory() as d:
        for units in "", "200,200,2000,0":
            code, out, err = laser("build", "kinds.lsr", "-o", Path(d, f"kinds{len(units)}.dylib"), env={"LASER_UNITS": units} if units else {})
            done = sp.run([sys.executable, "-c", call, Path(d, f"kinds{len(units)}.dylib")], capture_output=True, text=True)
            bad += "" if (code, done.stdout) == (0, "3 1 True\n") else f"  as a library{units and ' of several files'}: {out}{err}{done.stdout!r} {done.stderr!r}\n"
        # Two kinds of key that are the same in C make one map there, under the smaller name, and one that is not the same makes another. All of them answer as they should.
        ids = "".join(f"record {n}: {field}: {t}\npub fn find{n}(xs: u32[]) -> u32:\n\tvar m: Map[{n}, u32]\n\tfor x, i in xs: m.set({n}({field}: x), i)\n\treturn m.get_or({n}({field}: xs[0]), 99) + m.entries.len\n"
                      for n, field, t in (("User", "n", "u32"), ("Post", "n", "u32"), ("Wide", "n", "u64")))
        Path(d, "ids.lsr").write_text("use map\n" + ids)
        for units in "", "200,200,2000,0":
            code, out, err = laser("build", Path(d, "ids.lsr"), "-o", Path(d, "ids.dylib"), env={"LASER_UNITS": units} if units else {})
            done = sp.run([sys.executable, "-c", "import ctypes as c, sys; lib = c.CDLL(sys.argv[1]); xs = (c.c_uint32 * 12)(5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 5, 1); print(lib.findUser(xs, 12), lib.findPost(xs, 12), lib.findWide(xs, 12))", Path(d, "ids.dylib")], capture_output=True, text=True)
            bad += "" if (code, done.stdout) == (0, "21 21 21\n") else f"  three kinds of key: {out}{err}{done.stdout!r} {done.stderr!r}\n"
        laser("build", Path(d, "ids.lsr"), "-o", Path(d, "ids.c"))
        there = set(re.findall(r"\bf_std_map_set__\w+", Path(d, "ids.c").read_text()))
        bad += "" if there == {"f_std_map_set__Post__u32", "f_std_map_set__Wide__u32"} else f"  copies in C: {sorted(there)}\n"
        for units in {}, {"LASER_UNITS": "200,200,2000,0"}:
            code, out, err = laser("build", "kinds.lsr", "--js", "-o", Path(d, "kinds.node"), env=units)
            bad += "" if not code and b"jscall_how_many_kinds" in Path(d, "kinds.node").read_bytes() else f"  no door for JavaScript {units}: {out}{err}\n"
            code, out, err = laser("build", "kinds.lsr", "--wasm", d, env=units)
            if "WebAssembly needs a clang" not in err and shutil.which("node"):
                done = sp.run(["node", "-e", f"import('{d}/kinds.mjs').then(m => console.log(m.how_many_kinds([4, 9, 4, 1, 9, 4]), m.best_of([4, 9, 4]), m.how_many_kinds(Array.from({{length: 999}}, (_, i) => i % 77))))"], capture_output=True, text=True)
                bad += "" if (code, done.stdout) == (0, "3 1 77\n") else f"  as WebAssembly {units}: {out}{err}{done.stdout!r} {done.stderr!r}\n"
    return bad


def repaired():
    """What only a build shows: a list that a `let` in `at once` owns is given back, and `stops` tells the stack of a `pub` function too."""
    bad, call = "", "import ctypes as c, resource, sys; f = c.CDLL(sys.argv[1]).leaky\nfor _ in range(200): assert f(2000000) == 4000000\nprint(resource.getrusage(resource.RUSAGE_SELF).ru_maxrss >> 20)"
    with tempfile.TemporaryDirectory() as d:
        a, b = Path(d, "a.lsr"), Path(d, "b.lsr")
        a.write_text("fn make(n: u32) -> u8[+]:\n\tvar xs: u8[+]\n\txs.add_many(n, 1)\n\treturn xs\npub fn leaky(n: u32) -> u32:\n\tat once:\n\t\tlet a = make(n)\n\t\tlet b = make(n)\n\treturn a.len + b.len\n")
        code, out, err = laser("build", "--cores", a, "-o", Path(d, "a.dylib"))
        done = sp.run([sys.executable, "-c", call, Path(d, "a.dylib")], capture_output=True, text=True)
        if code or not done.stdout or int(done.stdout) > (200 if sys.platform == "darwin" else 1):      # Linux counts in KB
            bad += f"  200 times 4 MB: {out}{err}{done.stdout} {done.stderr}\n"
        b.write_text("pub fn deep(i: u32) -> u32:\n\tvar xs: u32[200000]\n\txs[i % 200000] = i\n\treturn xs[i / 2 % 200000]\n")
        out = laser("stops", b)[1]
        if "takes 0.8 MB of stack" not in out:
            bad += f"  not a word of the stack: {out}\n"
        b.write_text("record State:\n\tt1: u8\n\tacc: u32\npub fn arms(xs: u8[]) -> u32:\n\tvar s = State(t1: 0, acc: 0)\n\tvar i: u32\n\twhile i < xs.len:\n\t\ts.t1 = xs[i] & 3\n\t\ti += 1\n\t\tmatch s.t1:\n"
                     "\t\t\t0: s.acc +%= u32(s.t1) +% 1\n\t\t\t1: s.acc +%= 20\n\t\t\t2: s.acc +%= 300\n\t\t\t_: return s.acc\n\treturn s.acc\n")
        out = "".join(laser("build", b, "-o", Path(d, "b.dylib"))[1:])
        call = "import ctypes as c, sys; print(c.CDLL(sys.argv[1]).arms((c.c_uint8 * 6)(4, 1, 2, 0, 3, 1), 6))"
        out += "" if out else sp.run([sys.executable, "-c", call, Path(d, "b.dylib")], capture_output=True, text=True).stdout
        if out != "322\n":                                # a field is called `t1`, as what C has in between is
            bad += f"  a field t1: {out[-300:]}\n"
        b.write_text("const LOW = -40\npub fn below(x: f64) -> u32: return u32(-(-(-LOW)) - x * -1.5 - -LOW) if x < -LOW else 3\n")
        out = "".join(laser("build", b, "-o", Path(d, "b.dylib"))[1:]) or str(ctypes.CDLL(Path(d, "b.dylib")).below(ctypes.c_double(10)))
        bad += "" if out == "15" else f"  a minus before a number below zero: {out[-300:]}\n"      # `--` is something else in C
        same = Path(d, "same.lsr")                         # each beside itself without `at once`
        same.write_text("record Big: len: u64\nfn u64(x, y: u32) -> u64: return 999\n" + "".join(f"""fn last{k}(xs: u32[], k: u32) -> u32: return xs[k % xs.len] if xs.len > 0 else k
fn tally{k}(edit counts: u32[], x: u32): counts[x % 4] += 1
fn both{k}(edit xs: u32[], k: u32): xs[k % 4] +%= last{k}(xs, k)
pub fn over{k}(edit xs: u32[]):
	let h = xs.len / 2
	read q = xs[h..<xs.len]
	for edit x in xs[h..<xs.len]{w}: x +%= last{k}(q, 1)
pub fn tallied{k}(xs: u32[], edit counts: u32[]):
	if counts.len != 4: return
	for x in xs{w}: counts.tally{k}(x)
pub fn in_block{k}(edit xs: u32[]):
	if xs.len < 8: return
	at once:
		xs[0..<4].both{k}(1)
		both{k}(edit xs[4..<8], 2)
pub fn counted{k}(xs: u32[], many: u64, edit counts: u64[]):
	if counts.len != 4: return
	for i in 0..<many{w}: counts[0] +%= i
	for row in xs by 3{w}:
		for j in 0..<row.len: counts[j] +%= u64(row[j], 0)
pub fn small{k}(many: u16) -> u32:
	var n: u32
	for i in u8(3)..<u8(many & 0xff){w}: n +%= i
	for i in u16(5)..<many{w}: n +%= i
	return n
pub fn adds_up{k}(xs: u32[], b: Big, edit to: i64[]):
	for x in xs{w}:
		for i in 0..<b.len: to[0] += 1000000000
pub fn early{k}(xs: u32[], ys: u32[]) -> u32:
	for x, i in xs{w}:
		if x == 999: return i
		var t: u32 = 0
		for j in 0..<ys.len: t +%= ys[j]
		if t == 12345: return i
	return xs.len
""" for k, w in ((0, ""), (1, " at once"))))
        code, out, err = laser("build", "--cores", same, "-o", Path(d, "same.dylib"))
        done = sp.run([sys.executable, "-c", """import ctypes as c, sys
lib, got = c.CDLL(sys.argv[1]), []
for k in "01":
    for n in 8, 41, 200000:
        xs, four = (c.c_uint32 * n)(*(i * 7919 % 100003 for i in range(n))), (c.c_uint32 * 4)()
        getattr(lib, "tallied" + k)(xs, n, four, 4), getattr(lib, "over" + k)(xs, n), getattr(lib, "in_block" + k)(xs, n)
        eight = (c.c_uint64 * 4)()
        getattr(lib, "counted" + k)(xs, n, c.c_uint64(n), eight, 4)
        got += [list(xs), list(four), list(eight), getattr(lib, "early" + k)(xs, n, xs, n), getattr(lib, "small" + k)(c.c_uint16(n))]
assert got[:15] == got[15:] and sum(got[1]) == 8 and got[9] == 1627
import os
for k in "01":                                              # none of these additions fits, and nobody may miss that
    if os.fork() == 0:
        to = (c.c_int64 * 1)(4928404740854775807)
        getattr(lib, "adds_up" + k)((c.c_uint32 * 2)(), 2, c.byref(c.c_uint64(2147483649)), to, 1), os._exit(0)
    assert os.wait()[1] != 0""", Path(d, "same.dylib")], capture_output=True, text=True)
        if code or done.returncode:
            bad += f"  not the same with at once: {out}{err}{done.stderr[-500:]}\n"
        sums = Path(d, "sums.lsr")                          # each kind of sum, some of which can't grow beyond a `u32`
        sums.write_text("pub fn sums(xs: u8[], ys: u16[], zs: i32[], edit to: i64[]):\n\tvar a: u32 = 0\n\tvar b: u32 = 7\n\tvar c: u64 = 0\n\tvar d: i32 = 5\n\tfor x, i in xs at once:\n\t\tif x == 0: a += 1\n"
                        "\t\tb += u32(x)\n\t\tc += u64(ys[i]) * 65537\n\t\td -= zs[i]\n\tto[0..<4] = [i64(a), i64(b), i64(c), i64(d)]\n")
        code, out, err = laser("build", "--cores", sums, "-o", Path(d, "sums.dylib"))
        done = sp.run([sys.executable, "-c", """import ctypes as c, sys
n = 300000
xs, ys, zs, to = (c.c_uint8 * n)(*(i % 7 for i in range(n))), (c.c_uint16 * n)(*(i % 60000 for i in range(n))), (c.c_int32 * n)(*(i % 5 - 2 for i in range(n))), (c.c_int64 * 4)()
c.CDLL(sys.argv[1]).sums(xs, n, ys, n, zs, n, to, 4)
assert list(to) == [list(xs).count(0), 7 + sum(xs), 65537 * sum(ys), 5 - sum(zs)], list(to)""", Path(d, "sums.dylib")], capture_output=True, text=True)
        if code or done.returncode:
            bad += f"  sums on several cores: {out}{err}{done.stderr[-500:]}\n"
    return bad


def counted_in_js():
    """What a name shares, how long a constant is and the last lane are the same for JavaScript."""
    if not shutil.which("node"):
        return ""
    with tempfile.TemporaryDirectory() as d:
        code, out, err = laser("build", "counted.lsr", "--wasm", Path(d, "out"))
        shutil.copy(HERE / "js/counted.mjs", d)
        return f"  {out}{err}\n" if code else "".join(x + "\n" for x in sp.run(["node", "counted.mjs"], cwd=d, capture_output=True, text=True).stderr.split("\n") if x)


def needed():
    """Whatever a library needs from outside is a name that no `pub` function may have."""
    from program import TAKEN
    bad = ""
    with tempfile.TemporaryDirectory() as d:
        for f in "kinds", "crowd", "doors", "once", "reals", "tree", "special", "shares":
            code, out, err = laser("build", f"{f}.lsr", "-o", Path(d, "x.dylib"))
            if code:
                bad += f"  {f}: {out}{err}\n"
                continue
            names = {n.split("@")[0] for n in sp.run(["nm", "-u", Path(d, "x.dylib")], capture_output=True, text=True).stdout.split() if len(n) > 1}
            names = {n[1:] if sys.platform == "darwin" else n for n in names}
            bad += "".join(f"  {f} needs {n}\n" for n in sorted(names) if n not in TAKEN and not re.match("_|pthread_|os_unfair_", n))
    return bad


def states():
    """Blocks that say which comes next go straight there. Without that nobody would notice but by the clock."""
    with tempfile.TemporaryDirectory() as d:
        laser("build", "states.lsr", "-o", Path(d, "a.c"))
        text = Path(d, "a.c").read_text()
    here = lambda f: re.search(rf"^[^\n;]*\bf_{f}\([^;\n]*\{{\n.*?^\}}", text, re.M | re.S)[0]
    return "".join(f"  {f} has {n} jumps that know where, not {want}, or a table\n" for f, want in (("blocks", 5), ("two", 2), ("promised", 2)) if (n := len(re.findall(r"goto step\d+_\d+;", here(f)))) != want or "*const step" in here(f))


def crowd():
    """With as many turns as wake the other cores, as one C file and as several, built anew and then with what was kept."""
    bad, call = "", """
import ctypes as c, sys
lib, n = c.CDLL(sys.argv[1]), 300000
v = [i * 7919 % 100003 for i in range(n)]
xs, out = (c.c_uint32 * n)(*v), (c.c_uint32 * n)()
lib.a.restype = c.c_uint64
assert lib.a(xs, n, 50000) == sum((x & 255) + ((x & 15) + 1 if x < 50000 else 0) for x in v) + v.index(50000)
lib.c(xs, n, out, n)
assert list(out) == [1 if x == 5 else 2 for x in v]"""
    for units in {}, {"LASER_UNITS": "40,64,2000000,2500"}, {"LASER_UNITS": "200,200,2000,0"}:
        with tempfile.TemporaryDirectory() as d:
            for turn in range(2):
                code, out, err = laser("build", "--cores", "crowd.lsr", "-o", Path(d, f"crowd{turn}.dylib"), env={**units, "LASER_CACHE": str(Path(d, "cache"))})
                done = sp.run([sys.executable, "-c", call, Path(d, f"crowd{turn}.dylib")], capture_output=True, text=True)
                bad += f"  {units}, time {turn}: {out}{err}{done.stderr}\n" if code or done.returncode else ""
            code, out, err = laser("build", "crowd.lsr", "--js", "-o", Path(d, "crowd.node"), env=units)       # no threads there, if it has lists
            bad += f"  for JavaScript {units}: {out}{err}\n" if code else ""
            code, out, err = laser("build", "held.lsr", "--wasm", d, env=units)
            if "WebAssembly needs a clang" not in err and shutil.which("node"):
                call_ = "const x = new m.std_map_Map__u32__u32(); x.keep(4, 9); console.log(m.pair(3, 0.5), m.pairs([1, 9]), m.total([{one: 7, two: true}, {one: 8, two: false}]), x.kept(4), x.kept(5))"
                done = sp.run(["node", "-e", f"import('{d}/held.mjs').then(m => {{ {call_} }})"], capture_output=True, text=True)
                bad += "" if (code, done.stdout) == (0, "{ one: 3, two: 0.5 } [ { one: 1, two: false }, { one: 9, two: true } ] 7 9 0\n") else f"  as WebAssembly {units}: {out}{err}{done.stdout!r} {done.stderr!r}\n"
    return bad


def names_once():
    """The parts of `Body` and `Proof` share one set of names. If two parts use one for different things, one of them is lost without a word."""
    sys.path.insert(0, str(HERE.parent))
    from body import Body
    from stops import Proof
    bad = ""
    for kind in Body, Proof:
        seen = {}
        for part in kind.__bases__ if kind is Proof else (kind, *kind.__bases__):
            for n in vars(part):
                if callable(vars(part)[n]) and n[:2] != "__" and part is not Body or kind is Body and callable(vars(part)[n]) and n[:2] != "__":
                    seen.setdefault(n, []).append(part.__name__)
        bad += "".join(f"  {n} is in {' and '.join(x)}\n" for n, x in seen.items() if len(x) > 1)
    # What JavaScript lends has a body of its own. Whatever that says anew has to hand on what it doesn't know, or it hides a part of `Body` by accident: `list_of` did, and no fact with `each` could be built with --js.
    import inspect
    from js_laid import LaidBody
    for n, f in vars(LaidBody).items():
        if inspect.isfunction(f) and hasattr(Body, n) and f"super().{n}(" not in inspect.getsource(f):
            bad += f"  {n} in LaidBody hides the one in Body\n"
    from lower import Seen                                  # and nobody may keep something under the name of a method
    for kind in Proof, LaidBody, Seen:
        text = "".join(inspect.getsource(part) for part in kind.__mro__[:-1])
        for n in sorted({n for names in re.findall(r"^ +((?:self\.\w+(?:, )?)+) = ", text, re.M) for n in re.findall(r"self\.(\w+)", names)}):
            bad += f"  {n} in {kind.__name__} is a method, and something is kept under that name\n" if callable(getattr(kind, n, None)) else ""
    return bad


def lanes():
    """What `stops` says of lanes is what happens: a run finds each assert that it lists."""
    want = {i for i, line in enumerate((HERE / "lanes.lsr").read_text().split("\n"), 1) if "//!" in line}
    code, out, err = laser("ask", "lanes.lsr", "--seconds", "0.1")
    got = {int(i) for i in re.findall(r"the assert is false, lanes.lsr:(\d+)", out)}
    return "".join(f"  no run gets to line {i}\n" for i in sorted(want - got) if i < 190) + "".join(f"  line {i} fails\n" for i in sorted(got - want))


def words_of_floats():
    """A processor says in a short way if a float is a word. That is what the long way says, and four mistakes in it are found. The one with `asm goto` is one of Clang's where it makes vectors of code without a loop, so there it may."""
    bad, text, m1 = "", (HERE.parent / "rt.h").read_text(), ["-mcpu=apple-m1"] * (platform.machine() == "arm64")
    ways = [("", "", ["-O3", *m1]), ("", "", ["-O0", *m1]), ("", "", ["-O3"] if not m1 else ["-O3", "-march=armv8-a"])]
    ways += [("__builtin_expect(same, 1) || a == 0;", "same;", ["-O3", *m1]), ("WIDE(i64, t,", "FROM(i64, t,", ["-O3", *m1]),
             ('int same; __asm__("fjcvtzs %w0, %d2" : "=r"(w), "=@cceq"(same) : "w"((f64)a)); *r = (t)w; return __builtin_expect(same, 1) || a == 0;',
              '__asm__ goto("fjcvtzs %w0, %d1\\n\\tb.ne %l2" : "=r"(w) : "w"((f64)a) : "cc" : no); *r = (t)w; return 1; no: *r = 0; return a == 0;', ["-O3", *m1]), ("(t)CUT((f64)a); return (from)*r == a;", "(t)CUT((f64)a); return 1;", ["-O3", *m1])] if m1 else []
    for old, new, flags in ways:
        with tempfile.TemporaryDirectory() as d:
            assert not old or text.count(old) == 1, old
            Path(d, "rt.h").write_text(text.replace(old, new) if old else text)
            done = sp.run(["clang", *(NO_SLP if "goto" not in new else NO_SLP[2:]), *flags, "-w", "-I", d, "-I", HERE.parent, HERE / "words_of_floats.c", "-o", Path(d, "x")], capture_output=True, text=True)
            done = done if done.returncode else sp.run([Path(d, "x")], capture_output=True, text=True)
            bad += "" if (done.returncode, " wrong" in done.stdout) == (int(bool(old)), True) else f"  {flags} {new}: {done.stdout[-500:]}{done.stderr[-500:]}\n"
    return bad


def arms_and_few():
    """A `guess` keeps C on its way in the arm that leaves, as C forgets there what it has read. And a loop whose few turns C can count is left to C, with nothing for a long one."""
    bad = ""
    with tempfile.TemporaryDirectory() as d:
        a, c = Path(d, "a.lsr"), Path(d, "a.c")
        a.write_text("inline fn sum_of(xs: u32[], n: u32) -> u32:\n\tvar s: u32 = 0\n\tfor i in 0..<n: s +%= xs[i]\n\treturn s\n"
                     "pub fn few(xs: u32[]) -> u32: return sum_of(xs, 20) if xs.len >= 20 else 0\npub fn many(xs: u32[], n: u32) -> u32: return sum_of(xs, n) if n <= xs.len else 0\n"
                     "pub fn out_of_it(xs: u32[], i: u32) -> u32:\n\tvar s: u32 = 1\n\tif guess(i < xs.len): s += xs[i] % 7\n\telse: return 0\n\treturn s\n"
                     "pub fn with_it(xs: u32[], i: u32) -> u32:\n\tvar s: u32 = 1\n\tif guess(i < xs.len): return xs[i]\n\telse: s = 5\n\treturn s\n")
        code, out, err = laser("build", a, "-o", c)
        text = c.read_text() if not code else ""
        for name, first in ("out_of_it", "else"), ("with_it", "JUMP"):
            body = text.partition(f" f_{name}(S_u32 p_xs, u32 p_i) {{\n")[2].partition("\n}\n")[0]
            if body.count("JUMP;") != 1 or (body.find("JUMP;") > body.find("} else {")) != (first == "else"):
                bad += f"  the jump of {name} is in the wrong arm: {out}{err}{body}\n"
        c.write_text(text + "\n")
        done = sp.run(["clang", "-w", "-DSHIP", "-fno-strict-aliasing", *NO_SLP, "-I", str(HERE.parent), "-O2", "-S", "-o", Path(d, "a.s"), c], capture_output=True, text=True)
        lines = {n: len(re.findall(r"^\t[a-z]", x, re.M)) for n, x in re.findall(r"^_?(few|many):(.*?)\.cfi_endproc", Path(d, "a.s").read_text() if not done.returncode else "", re.M | re.S)}
        if not 0 < 2 * lines.get("few", 0) < lines.get("many", 0):
            bad += f"  twenty turns take {lines} instructions: {done.stderr[:600]}\n"
    return bad


def how_many():
    """The compiler says how many elements a piece can have, for its proofs and for what comes from outside, and C says it for what a list may grow to. That has to be one number, whatever is in there."""
    kinds = ["bool", "Kind", "Maybe", "Flag", "Both", "Named", "Three", "Large", "u8", "u64", "f32"]
    text = "sum Kind: A, B, C\nsum Maybe: None, Some(a: u32), Many(x: u64, on: bool)\nrecord Flag: on: bool\nrecord Both:\n\ton: bool\n\tn: u32\nrecord Named:\n\tk: Kind\n\tname: u8[+]\n\tr: Both\nrecord Three: xs: Named[3]\n" \
        "record Large: xs: Named[40000]\nsum Trouble: Bad\n" + "".join(f"pub fn many{k}(xs: {t}[]) -> u32: return xs.len\n" for k, t in enumerate(kinds)) + "".join(
            f"fn maybe{k}(x: u32) -> {t} or Trouble:\n\tif x == 0: return Trouble.Bad\n\treturn {v}\n" for k, (t, v) in enumerate((("u32", "x"), ("bool", "x > 5"), ("Both", "Both(on: true, n: x)"), ("Maybe", "Maybe.None"), ("u8[5]", "[1, 2, 3, 4, 5]"), ("Kind", "Kind.A")))) + \
        "fn waits(x: u32, on: bool) -> u32:\n\tlet v = u8x16(3)\n\tlet w = u8x32(4)\n" + "".join(f"\tlet m{k} = maybe{k}(x)\n" for k in range(6)) + "\twait 1\n" + "".join(
            f"\tmatch m{k}:\n\t\tFine(_): pass\n\t\tFailed(_): return {k}\n" for k in range(6)) + "\treturn u32(v[0]) + u32(w[1]) + u32(on)\npub fn starts(x: u32) -> u32:\n\tvar all: waits[+]\n\tvar r: waits\n\tlet _ = waits(edit r, x, true)\n\tall.add(r)\n\treturn all.len\n"
    with tempfile.TemporaryDirectory() as d:
        a, bad = Path(d, "a.lsr"), ""
        a.write_text(text)
        for f in (a, HERE / "repaired.lsr", HERE / "crowd.lsr"):
            g = __import__("program").Program(f)
            c = __import__("laws").library(g, quick=False)
            if g.errors:
                return "; ".join(f"{g.where(e.at)}: {e.what}" for e in g.errors[:4])
            types = [*(g.type(t) for t in ("bool", "u8", "u16", "u32", "u64", "f32", "f64"))] + [t for t in list(g.known.values()) if t and not (t[0] == "or" and t[1] and t[1][0] == "vec")]
            Path(d, "a.c").write_text(c + "".join(f'\n_Static_assert({g.takes(t)} == sizeof({g.c(t)}) && {g.most(t)}u == LIMIT_(sizeof({g.c(t)})), "{g.c(t)}");' for t in types))
            done = sp.run(["clang", "-DSHIP", "-w", "-fsyntax-only", "-I", HERE.parent, Path(d, "a.c")], capture_output=True, text=True)
            bad += f"{f.name}: {done.stderr[:1500]}" if done.returncode or len(types) < 12 else ""
        return bad


def words_as_names():
    """Every word that the compiler has for a part of a program is a field here, next to an `at once` that ships without it, and none of them is lost. And a function may be called like the type of what it takes."""
    words = sorted({w for f in HERE.parent.glob("*.py") for w in re.findall(r'def [se]_([a-z]+)\(|\(\(?"([a-z]+)",', f.read_text()) for w in w if w})
    text = "pub fn twice(edit ys: u32[]):\n\tfor edit y in ys at once: y = y *% 2\n" + "".join(f"record R_{w}: a1: u32, {w}: u32, z1: u32\npub fn g_{w}(x: u32) -> u32:\n\tlet r = R_{w}(a1: 1, {w}: x, z1: 2)\n"
                                                                                              f"\treturn r.{w} +% r.z1 +% u32(size(R_{w}))\n" for w in words if w != "edit")
    with tempfile.TemporaryDirectory() as d:
        a, c = Path(d, "a.lsr"), Path(d, "a.c")
        a.write_text(text)
        code, out, err = laser("build", a, "-o", c)
        made = c.read_text() if not code else ""
        a.write_text("".join(f"pub fn {t}(p: {t}[4], edit o: {t}[4]): o[0] = p[0]\n" for t in ("u32", "f32", "i64")))
        code, out, more = (code, "", "") if code else laser("build", a, "-o", c)
        err += more * bool(code)
    lost = [w for w in words if w != "edit" and not re.search(rf"u32 {w}__?; u32 z1_; }}[^;]* T_R_{w};", made)]
    return f"  of {len(words)} words these are lost: {lost} {err[:600]}\n" if code or lost or "once" not in words or len(words) < 100 else ""


def undecided():
    """The prover has more words than SUCCESS and FAILURE, for checks that it gave up on. Nothing is shown then."""
    import bounded
    import stops as tool
    from question import question
    bad = ""
    with tempfile.TemporaryDirectory() as d:
        Path(d, "one.lsr").write_text("fn one(xs: u32[], i: u32) -> u32: return xs[i]\n")
        g, prover = tool.Model(Path(d, "one.lsr")), Path(d, "prover")
        text = question(g, next(iter(g.fns("fn"))))
        for one, all_ in ("SUCCESS", "SUCCESSFUL"), ("UNKNOWN", "INCONCLUSIVE"), ("ERROR", "ERROR"), ("NOT CHECKED", "FAILED"), ("SUCCESS", "ERROR"):
            prover.write_text(f"#!/bin/sh\necho '[q.assertion.1] line 1 at 16777217 0: SUCCESS'\necho '[q.assertion.2] line 2 at 16777218 0: {one}'\necho 'VERIFICATION {all_}'\n")
            prover.chmod(0o755)
            got = tool.asked(prover, text, 20), bounded.bounded(prover, "", "x", 1)[0]
            if (isinstance(got[0], dict), got[1] == "always") != ((one, all_) == ("SUCCESS", "SUCCESSFUL"), all_ == "SUCCESSFUL"):
                bad += f"  {one}, VERIFICATION {all_}: {str(got)[:160]}\n"
    return bad


def script(name, *args):
    done = sp.run([sys.executable, "-B", HERE / name, *map(str, args)], capture_output=True, text=True)
    return done.stdout[-3000:] + done.stderr[-3000:] if done.returncode else ""


def main():
    for x in "ASAN", "UBSAN", "TSAN":                       # a report doesn't need names here, and `atos`, which looks them up, sometimes hangs on a Mac
        os.environ.setdefault(f"{x}_OPTIONS", "symbolize=0")
    programs = (HERE / "wrong.txt").read_text().split("--------\n")[1:] + ["law one(): assert true  //! a program has at most 256 files, and one of more than 65,000 lines counts as several" + "\n" * (1 << 24)]
    jobs = {f"wrong program {i}": lambda t=t: wrong(t) for i, t in enumerate(programs, 1)}
    jobs.update({f"{x[0]} ({x[1]})": lambda x=x: command(*x) for x in COMMANDS})
    jobs.update({"words of floats": words_of_floats, "build doors.lsr": doors, "build tree.lsr": holder, "old_memory.py": lambda: script("old_memory.py"), "ways.py": lambda: script("ways.py"),
                 "each name once": names_once, "build kinds.lsr": built_kinds, "counted.lsr in JavaScript": counted_in_js, "build crowd.lsr": crowd, "build states.lsr": states, "what only a build shows": repaired, "rows.lsr": rows, "arms and few turns": arms_and_few, "words as names": words_as_names, "how many elements": how_many, "what libraries need": needed, "names.py": lambda: script("names.py"), "names of functions from outside": lambda: script("names.py", "--extern"), "names in C's headers": lambda: script("names.py", "--headers"), "LTO takes in what is pub": lambda: script("names.py", "--lto"), "found.py": lambda: script("found.py"), "stops looks.lsr": lambda: stops("looks.lsr"), "stops kinds.lsr": lambda: stops("kinds.lsr"), "stops hunted.lsr": lambda: stops("hunted.lsr"), "limits.py": lambda: script("limits.py"), "edges.py": lambda: script("edges.py"), "texts.py": lambda: script("texts.py", 1, 40000), "kinds.py": lambda: script("kinds.py", 1, 60), "stops short.lsr": lambda: stops("short.lsr"), "loops for many types": led, "proved for many types": every_size, "stops every_size.lsr": lambda: stops("every_size.lsr"), "grows.py": lambda: script("grows.py", 1, 8), "README.md": guide, "stops stops.lsr": stops, "stops grown.lsr": lambda: stops("grown.lsr"), "stops each.lsr": lambda: stops("each.lsr"), "stops fooled.lsr": lambda: stops("fooled.lsr"), "stops once.lsr": lambda: stops("once.lsr"), "stops copied.lsr": lambda: stops("copied.lsr"), "short.py": lambda: script("short.py", "--plant"), "once.py": lambda: script("once.py", 1, 3), "once.py --races": lambda: script("once.py", 50, 1, "--races"), "stops elements.lsr": lambda: stops("elements.lsr", "--seconds", 100), "elements.py": lambda: script("elements.py", 1, 3), "stops reals.lsr": lambda: stops("reals.lsr"), "stops lanes.lsr": lambda: stops("lanes.lsr"), "stops equal.lsr": lambda: stops("equal.lsr"), "stops changed.lsr": lambda: stops("changed.lsr"), "ask lanes.lsr": lanes, "lanes.py": lambda: script("lanes.py", 1),
                 "laws of every length": lambda: script("proofs.py", "proofs.lsr", "folds.lsr", "folds_many.lsr", "tricked.lsr"), "sums.py": lambda: script("sums.py", 1, 3), "torn.py": lambda: script("torn.py", 1, 1), "remembered.py": lambda: script("remembered.py"),
                 "facts.py": lambda: script("facts.py", 1, 3), "proves.py": lambda: script("proves.py", 1, 4), "guesses.py": lambda: script("guesses.py", 1, 4), "loops.py": loops, "loops without a proof": unproved, "a mistake beside a block": beside,
                 "js.py": lambda: script("js.py"), "print.py": lambda: script("print.py", 1, 50), "built.py": lambda: script("built.py"), "kept.py": lambda: script("kept.py", 3, 7), "units.py": lambda: script("units.py"), "tampered.py": lambda: script("tampered.py"), "lowered.py": lambda: script("lowered.py", 8, 3), "caught.py": lambda: script("caught.py"),
                 "check_blocks.py": lambda: script("check_blocks.py", "find 16", "copy", "bump", "count 16: ", "wrap", "cases", "by"),
                 "tried.py": lambda: script("tried.py"), "fails.py": lambda: script("fails.py"), "disk.py": lambda: script("disk.py", 200), "boundaries.py": lambda: script("boundaries.py"), "storage.py": lambda: script("storage.py"), "board.py": lambda: script("board.py"), "virt.py": lambda: script("virt.py"), "ships.py": lambda: script("ships.py"), "live.py": lambda: script("live.py"), "long.py": lambda: script("long.py"), "messages.py": lambda: script("messages.py"), "fromc.py": lambda: script("fromc.py"), **{f"namesakes.py {i}": lambda i=i: script("namesakes.py", str(i), "4") for i in range(4)}, "names_found.py": lambda: script("names_found.py"), "names_random.py": lambda: script("names_random.py"), "heap.py": lambda: script("heap.py"), **{f"leads.py {w}": lambda w=w: script("leads.py", f"({w})") for w in ("whole", "in parts", "for Linux")}, "raw.py": lambda: script("raw.py"), "fast.py adds": lambda: script("fast.py", "adds"), "fast.py refused": lambda: script("fast.py", "refused"), "reads.py": lambda: script("reads.py", 0, 0)})
    jobs.update({"stops shares.lsr": lambda: stops("shares.lsr"), "stops rings.lsr": lambda: stops("rings.lsr"), "stops pairs.lsr": lambda: stops("pairs.lsr"), "shares.py": lambda: script("shares.py"), "bindings.py": lambda: script("bindings.py"), "taken_in.py": lambda: script("taken_in.py"), "within.py": lambda: script("within.py"), "who_holds.py": lambda: script("who_holds.py"), "who_hunted.py": lambda: script("who_hunted.py"), "who_random.py": lambda: script("who_random.py", random.randrange(1 << 20), 2), "who_places.py": lambda: script("who_places.py", random.randrange(1 << 20), 1000), "who_exact.py": lambda: script("who_exact.py", random.randrange(1 << 20), 2000), "who_small.py": lambda: script("who_small.py", 4, 6000, random.randrange(1 << 20)), "who_again.py": lambda: script("who_again.py", random.randrange(1 << 20), 2, 40), "who_abreast.py": lambda: script("who_abreast.py", random.randrange(1 << 20), 2, 20), "no_answer.py": lambda: script("no_answer.py"), "standing.py": lambda: script("standing.py"), "clashes.py": lambda: script("clashes.py"), "elses.py": lambda: script("elses.py"), "meets.py": lambda: script("meets.py", random.randrange(1 << 20), 100), "nests.py": lambda: script("nests.py", 1, 100), "nests.py --prove": lambda: script("nests.py", 4, 25, "--prove"), "stops unseen.lsr": lambda: stops("unseen.lsr"), "unseen.py": lambda: script("unseen.py", 5, 40), "optimizer.py": lambda: script("optimizer.py"), "circles.py": lambda: script("circles.py", 1, 1000), "parts.py": lambda: script("parts.py"), "library.py": lambda: script("library.py", 1, 20000), "shares.py places": lambda: script("shares.py", "places"), "machines.py": lambda: script("machines.py"), "pieces.py": lambda: script("pieces.py"), "halves.py": lambda: script("halves.py"), "arms.py": lambda: script("arms.py", random.randrange(1 << 20), 200), "deep.py": lambda: script("deep.py", random.randrange(1 << 20), 4), "same of a sum": same_of_a_sum, "late and hidden": late_and_hidden, "stack of a ring": stack_of_a_ring, "shipped.py": lambda: script("shipped.py")})
    jobs.update({"tasks.py": lambda: script("tasks.py", 1, 6, 10), "tasks.py --thread": lambda: script("tasks.py", 50, 3, 5, "--thread"), "tasks.py --address": lambda: script("tasks.py", 80, 3, 5, "--address"),
                 "tasks.py --plant": lambda: script("tasks.py", 1, 6, 10, "--plant"), "tasks_wrong.py": lambda: script("tasks_wrong.py"), "tasks_model.py": lambda: script("tasks_model.py")})
    jobs.update({"who_waits.py": lambda: script("who_waits.py", 500, random.randrange(1 << 20))})
    jobs.update({"turns.py": lambda: script("turns.py", "--part", f"{random.randrange(1278)}/1278", "--workers", 1), "turns.py --as-written": lambda: script("turns.py", "last", "kept", "twofold", "swallowed", "beside", "neighbours", "halved", "factors", "records", "again", "told", "arms", "behind", "few", "largest", "--as-written", "--part", f"{random.randrange(900)}/900", "--workers", 1),
                 "straight.py": lambda: script("straight.py"), "stacks.py": lambda: script("stacks.py"), "stopped.py": lambda: script("stopped.py"), "low_parts.py": lambda: script("low_parts.py"), "readers.py": lambda: script("readers.py"), "order.py": lambda: script("order.py"), "files.py": lambda: script("files.py"), "vectors.py": lambda: script("vectors.py"), "far.py": lambda: script("far.py"),
                 "turns.py --way fast": lambda: script("turns.py", "--way", "fast", "--as-written", "--part", f"{random.randrange(1278)}/1278", "--workers", 1),
                 "turns.py --wasm": lambda: script("turns.py", "--wasm", "--part", f"{random.randrange(1278)}/1278", "--workers", 1), "turns.py sideways --wasm": lambda: script("turns.py", "sideways", "--wasm", "--part", f"{random.randrange(18)}/18", "--workers", 1),
                 "two_ops.py --wasm": lambda: script("two_ops.py", "--wasm", "--part", f"{random.randrange(300)}/300", "--workers", 1),
                 "planted.py --places": lambda: script("planted.py", "--places"),
                 "nans.py": lambda: script("nans.py", "--part", f"{random.randrange(900)}/900", "--workers", 1),
                 "two_ops.py": lambda: script("two_ops.py", "--part", f"{random.randrange(300)}/300", "--workers", 1)})
    jobs.update({"any_element.py": lambda: script("any_element.py", random.randrange(1 << 20), 80, 4), "any_element.py --plant": lambda: script("any_element.py", 5000, 40, 4, "--plant"),
                 "any_element.py --questions": lambda: script("any_element.py", "--questions"), "lanes_proved.py": lambda: script("lanes_proved.py", random.randrange(1 << 20), 120, 4),
                 "lanes_proved.py --plant": lambda: script("lanes_proved.py", 3, 60, 4, "--plant"), "what the prover leaves undecided": undecided})
    jobs.update({"added.py": lambda: script("added.py", 1, 3), "added.py --races": lambda: script("added.py", 50, 1, "--races"), "added.py --large": lambda: script("added.py", "--large"), "added.py --empty": lambda: script("added.py", "--empty")})
    jobs.update({"old_clang.py": lambda: script("old_clang.py"), "stops begins.lsr": lambda: stops("begins.lsr"), "begins.py": lambda: script("begins.py", random.randrange(1 << 20), 16, 4), "begins.py --plant": lambda: script("begins.py", "--plant")})
    jobs.update({"stops alike_lanes.lsr": lambda: stops("alike_lanes.lsr"), "stops lengths.lsr": lambda: stops("lengths.lsr"), "lengths.py": lambda: script("lengths.py", random.randrange(1 << 20)), "lengths.py --plant": lambda: script("lengths.py", "--plant"), "broken.py": lambda: script("broken.py"), })
    if platform.machine() == "arm64":
        jobs.update({"instructions.py": lambda: script("instructions.py"), "free.py": lambda: script("free.py", random.randrange(1 << 20)), "glue.py": lambda: script("glue.py", 1, 75), "where.py": lambda: script("where.py"), "arm.py": lambda: script("arm.py", 40, 100)} if sys.platform == "darwin" else {})
        jobs.update({"show kinds.lsr": lambda: command("show kinds.lsr", 0, ["best_of: ", r"how_many_kinds: .*find\[u32, u32\]", r"    may stop at std/map.lsr:\d+: "], ["__"]),
                     "time kinds.lsr": lambda: command("time kinds.lsr push stacks --old kinds.lsr", 0, [r"push in stacks: \d+ ns a call"], []),
                     "show rare.lsr": lambda: command("show rare.lsr", 0, ["one: .*, saves 4 registers also where nothing is called", "split: ", "always: "], ["the shortest way"]) + command("show rare.lsr one split always", 0, [r"  the shortest way without a call has 1\d instructions. The calls: c_slow \(rare.lsr:8\)$", "    if they are rare"], ["split: .*saves", "always: .*saves"]),
                     "show seen.lsr": seen, "time clock.lsr": lambda: command("time clock.lsr most much --old clock.lsr", 0, [r"most in much: [\d,]+ ns a call, and [\d,]+ in clock.lsr. That is \d\.\d\d \["], []),
                     "time clock.lsr (2)": lambda: command("time clock.lsr most nothing --old clock.lsr", 2, ["there is no function most or no law nothing in clock.lsr"], [])})
    for test in ("explanations.py", "locations.py", "proof_trials.py", "modular_progress.py", "safety.py", "page.py"):
        jobs[test] = lambda test=test: script(test)
    if hasattr(os, "fork"):
        jobs["edits.py"] = lambda: script("edits.py")
    if sys.platform == "darwin" and platform.machine() == "arm64":
        jobs["leaf validation"] = lambda: script("../../one/leaf/test_leaf.py")
        jobs["word validation"] = lambda: script("../../one/leaf/test_bits.py")
        jobs["record validation"] = lambda: script("../../one/leaf/test_records.py")
        jobs["dispatch questions"] = lambda: script("../../one/dispatch/test_cases.py")
        jobs["machine budgets"] = lambda: script("../../one/budgets/test.py")
    jobs["doubt.py"] = lambda: script("doubt.py")
    jobs = {n: f for n, f in jobs.items() if not sys.argv[1:] or any(x in n for x in sys.argv[1:])}
    def told(f):                                            # one that breaks is wrong, and the rest is run all the same
        try:
            return f()
        except Exception:
            return traceback.format_exc()
    with ThreadPoolExecutor(int(os.environ.get("JOBS", 6))) as pool:
        bad = 0
        for name, got in zip(jobs, pool.map(told, jobs.values())):
            print(f"{name}: {'ok' if not got else 'WRONG'}\n{got}", end="")
            bad += bool(got)
    print(f"{len(jobs) - bad} of {len(jobs)} are as they should be")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main())
