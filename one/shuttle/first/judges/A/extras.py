"""Beyond the thirteen: changes to what the notes leave to an argument, to see which of them verify.sh notices.

T  ds_set takes its triples from C as such, so n counts triples and not bytes. The laws, which call it, are adapted
W  ds_pull writes into p. The laws are adapted
J  the lengths at the way in from C are 64 bits wide again
S  n and cap change places at the way in from C (hand-in 2 has that among its ten)
U  a local array is `unset`, and a part of it is read that nobody wrote
E  one hop less than the hop count, with -%: for a hop count of 0 that is a loop of 2^64 - 1 turns
K  kind 3 of mistakes.md word for word, which takes two places: pot 32 passes, and a use without its mask"""
import shlex

L = "shuttle.lsr"
TRIPLE, CLEAR, LONG = ["set:00 00 00"], ["pull:00 00:0"], ["dip:1"]
GARBAGE = ["dip:0", "dip:1"]                            # on zeros, both have to leave only zeros
POT32 = ["set:00 20 00", "pull:01 00 00 00 00 00 00 01 00 00 00 11:1"]


def plain(warnings, door=None):
    """A build by hand, for a change that the hand-in's own build refuses: the same steps without that refusal."""
    if not door:                                        # hand-in 1: without the IS lines of build.sh
        return ("set -e; export LASER_CACHE=$PWD/by-hand LASER_TURNS=1; python3 -B r/laser.py build shuttle.lsr --allow none -o x.c; "
                "sed '/ DOOR(/s/size_t n_/uint32_t n_/g' x.c > y.c; clang -O3 -w -fno-strict-aliasing -ffp-contract=off -fno-stack-protector -fPIC -shared -o \"$0\" y.c").replace("sed '/ DOOR(/s/size_t n_/uint32_t n_/g' x.c > y.c" if warnings == "no sed" else "\0", "cp x.c y.c")
    return f"set -e; sed -i '' 's/-Werror/{warnings}/' build.sh; sh build.sh \"$0\""


LAWS1 = [(L, "	let settings: u8[9] = [0x00, 1, 1, 0x11, 2, 0xfe, 0x12, 1, 5]\n	assert ds_set(edit s, settings) == 0\n", "	let settings: Setting[3] = [Setting(tag: 0x00, pot: 1, value: 1), Setting(tag: 0x11, pot: 2, value: 0xfe), Setting(tag: 0x12, pot: 1, value: 5)]\n	assert ds_set(edit s, settings) == 0\n"),
         (L, "	if ds_set(edit s, p) < 0: assert s == state\n", "	read rows = p as Setting[] else: return\n	if ds_set(edit s, rows) < 0: assert s == state\n")]
LAWS3 = [(L, "	if ds_set(edit s, p) != 0: assert s == before\n", "	read rows = p as Setting[] else: return\n	if ds_set(edit s, rows) != 0: assert s == before\n"),
         (L, "	assert ds_set(edit s, [0, 1, 1, 0x11, 2, 0xfe, 0x12, 1, 5]) == 0\n", "	assert ds_set(edit s, [Setting(tag: 0, pot: 1, value: 1), Setting(tag: 0x11, pot: 2, value: 0xfe), Setting(tag: 0x12, pot: 1, value: 5)]) == 0\n")]
LAWS4 = [(L, "	assert ds_set(edit s, [0, 1, 1, 0x11, 2, 0xfe, 0x12, 1, 5]) == 0\n", "	assert ds_set(edit s, [Triple(tag: 0, pot: 1, value: 1), Triple(tag: 0x11, pot: 2, value: 0xfe), Triple(tag: 0x12, pot: 1, value: 5)]) == 0\n"),
         (L, "	if ds_set(edit s, p) < 0: assert s == was\n", "	read rows = p as Triple[] else: return\n	if ds_set(edit s, rows) < 0: assert s == was\n")]

def pots33(**more):
    """A 33rd pot, and so a state of 98 bytes, wherever its size is written."""
    def do(text):
        for a, b in [("u8[96]", "u8[98]"), ("pots: Pot[32]", "pots: Pot[33]"), *more.items()]:
            assert a in text, a
            text = text.replace(a, b)
        return text
    return do


changes = {
 "1": [
    ("T", None, "ds_set takes its triples from C as such", "a", TRIPLE, [(L, "pub fn ds_set(edit s: u8[96], p: u8[]) -> i32:\n	ships no memory, no extern\n	if p.len % 3 != 0: return NOT_TRIPLES\n	read rows = p as Setting[]\n", "pub fn ds_set(edit s: u8[96], rows: Setting[]) -> i32:\n	ships no memory, no extern\n")] + LAWS1, {"build": plain("")}),
    ("W", None, "ds_pull clears the count in p", "a", CLEAR, [(L, "pub fn ds_pull(edit s: u8[96], p: u8[], edit q: u8[]) -> i32:", "pub fn ds_pull(edit s: u8[96], edit p: u8[], edit q: u8[]) -> i32:"),
        (L, "	let head = 2 + 9 * k\n", "	let head = 2 + 9 * k\n	p[0] = 0                                        // so nobody prints it twice\n"),
        (L, "	let order: u8[13]", "	var order: u8[13]"), (L, "ds_pull(edit s, order, edit q)", "ds_pull(edit s, edit order, edit q)"),
        (L, "law an_error_changes_nothing(edit s: u8[96], p: u8[], edit q: u8[4]):", "law an_error_changes_nothing(edit s: u8[96], edit p: u8[], edit q: u8[4]):"), (L, "ds_pull(edit s, p, edit q)", "ds_pull(edit s, edit p, edit q)")], {"build": plain("")}),
    ("J", None, "build.sh without the sed line", "b", TRIPLE, [("build.sh", "sed '/ DOOR(/s/size_t n_/uint32_t n_/g' \"$new/laser.c\" > \"$new/shuttle.c\"\n", "cp \"$new/laser.c\" \"$new/shuttle.c\"\n")], {"build": plain("no sed")}),
    ("U", None, "the copy of the pots is `unset`, and only 16 of 32 are copied", "a", GARBAGE, [(L, "	let was = m.pots\n", "	var was: Pot[32] = unset\n	for i in 16..<32: was[i] = m.pots[i]\n")]),
    ("E", None, "one hop less than the hop count, with -%", "c", LONG, [(L, "	for i in 0..<u32(hops & 7):\n", "	at = pots[at].next & 31                         // the first hop\n	for i in 0..<u64(hops & 7) -% 1:\n")]),
    ("K", 3, "pot 32 passes, and pull uses it without its mask (two places)", "b", POT32, [(L, "if r.pot > 31:", "if r.pot > 32:"), (L, "m.pots[h.pot & 31]", "m.pots[h.pot]")]),
    ("P", None, "a 33rd pot, so a state of 98 bytes", "a", ["dip:0"], [(L, pots33(), None)], {"build": plain("")}),
 ],
 "2": [
    ("T", None, "ds_set takes its triples from C as such", "a", TRIPLE, [(L, "pub fn set_door(edit s: u8[96], p: u8[]) -> i32:\n	ships no memory, no extern\n	read settings = p as Setting[] else: return -1      // if the length is no multiple of three\n", "pub fn set_door(edit s: u8[96], settings: Setting[]) -> i32:\n	ships no memory, no extern\n")], {"build": plain("-Wno-incompatible-pointer-types", 1) + "; mv \"$0/shuttle.dylib\" \"$0.x\"; rm -r \"$0\"; mv \"$0.x\" \"$0\""}),
    ("W", None, "ds_pull clears the count in p", "a", CLEAR, [(L, "pub fn pull_door(edit s: u8[96], p: u8[], edit q: u8[]) -> i32:", "pub fn pull_door(edit s: u8[96], edit p: u8[], edit q: u8[]) -> i32:"),
        (L, "	if p.len < 2 + 9 * k: return -5\n", "	if p.len < 2 + 9 * k: return -5\n	p[0] = 0                                            // so nobody prints it twice\n")], {"build": plain("-Wno-incompatible-pointer-types-discards-qualifiers", 1) + "; mv \"$0/shuttle.dylib\" \"$0.x\"; rm -r \"$0\"; mv \"$0.x\" \"$0\""}),
    ("J", None, "size_t for uint32_t in door.c", "b", TRIPLE, [("door.c", "int32_t ds_set(uint8_t *s, const uint8_t *p, uint32_t n) {", "int32_t ds_set(uint8_t *s, const uint8_t *p, size_t n) {")]),
    ("U", None, "the copy of the state is `unset`, and only the shuttles are copied", "a", GARBAGE, [(L, "	let before = s as Printer\n	edit after = s as Printer\n", "	edit after = s as Printer\n	var before: Printer = unset\n	before.shuttles = after.shuttles\n")]),
    ("E", None, "one hop less than the hop count, with -%", "c", LONG, [(L, "	var at = pot\n	for _ in 0..<hops: at", "	var at = s.pots[pot & 31].next                          // the first hop\n	for _ in 0..<u64(hops) -% 1: at")]),
    ("K", 3, "pot 32 passes, and pull_door uses it without its mask (two places)", "b", POT32, [(L, "if x.pot > 31:", "if x.pot > 32:"), (L, "let pot = shuttle.pot & 31", "let pot = shuttle.pot")]),
    ("P", None, "a 33rd pot, so a state of 98 bytes", "a", ["dip:0"], [(L, pots33(**{"s as Pot[48]": "s as Pot[49]"}), None)]),
 ],
 "3": [
    ("T", None, "ds_set takes its triples from C as such", "a", TRIPLE, [(L, "pub fn ds_set(edit s: Printer, p: u8[]) -> i32:\n	ships no memory, no extern\n	read settings = p as Setting[] else: return -1      // if p.len isn't a multiple of three\n", "pub fn ds_set(edit s: Printer, settings: Setting[]) -> i32:\n	ships no memory, no extern\n")] + LAWS3, {"build": plain("-Wno-incompatible-pointer-types", 1)}),
    ("W", None, "ds_pull clears the count in p", "a", CLEAR, [(L, "pub fn ds_pull(edit s: Printer, p: u8[], edit q: u8[]) -> i32:", "pub fn ds_pull(edit s: Printer, edit p: u8[], edit q: u8[]) -> i32:"),
        (L, "	if p.len - 2 < size: return -5\n", "	if p.len - 2 < size: return -5\n	p[0] = 0                                            // so nobody prints it twice\n"),
        (L, "law a_refused_pull_changes_nothing(edit s: Printer, p: u8[], edit q: u8[]):", "law a_refused_pull_changes_nothing(edit s: Printer, edit p: u8[], edit q: u8[]):"), (L, "ds_pull(edit s, p, edit q)", "ds_pull(edit s, edit p, edit q)"),
        (L, "	assert ds_pull(edit s, [1, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 1, 3], edit q) == 2\n", "	var order: u8[13] = [1, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 1, 3]\n	assert ds_pull(edit s, edit order, edit q) == 2\n")], {"build": plain("-Wno-incompatible-pointer-types-discards-qualifiers", 1)}),
    ("J", None, "size_t for uint32_t in boundary.c", "b", TRIPLE, [("boundary.c", "int32_t ds_set(uint8_t *s, const uint8_t *p, uint32_t n) {", "int32_t ds_set(uint8_t *s, const uint8_t *p, size_t n) {")]),
    ("S", None, "n and cap change places in boundary.c", "a", ["pull:01:2"], [("boundary.c", "door_pull((Printer *)s, p, n, q, cap)", "door_pull((Printer *)s, p, cap, q, n)")]),
    ("U", None, "the arrays of ds_dip are `unset`, and a shuttle without hops is left out", "a", GARBAGE, [(L, "	var to, more: u8[16]                                // where each shuttle goes, and the tint that it brings there\n	var left = u32(mask)\n	while left != 0:\n		keep left <= 0xffff\n		let i = trailing(left)\n		left &= left - 1\n", "	var to: u8[16] = unset                              // where each shuttle goes\n	var more: u8[16] = unset                            // and the tint that it brings there\n	var left = u32(mask)\n	while left != 0:\n		keep left <= 0xffff\n		let i = trailing(left)\n		left &= left - 1\n		if s.pairs[i].value == 0: continue              // no hops, so it stays\n")]),
    ("E", None, "one hop less than the hop count, with -%", "c", LONG, [(L, "	for i in 0..<u32(hops & 7):\n", "	at = s.pairs[16 + at].pot & 31                      // the first hop\n	for i in 0..<u64(hops & 7) -% 1:\n")]),
    ("K", 3, "pot 32 passes, and print uses it without its mask (two places)", "b", POT32, [(L, "if x.pot > 31:", "if x.pot > 32:"), (L, "let pot = shuttle.pot & 31", "let pot = shuttle.pot")]),
    ("P", None, "a 33rd pot, so a state of 98 bytes", "a", ["set:30 00 00"], [(L, "record Printer: pairs: Pair[48]", "record Printer: pairs: Pair[49]"), (L, "if x.tag > 47:", "if x.tag > 48:"), (L, "y.tag < 48", "y.tag < 49")], {"build": "set -e; sed -i '' '/_Static_assert/d' boundary.c; sh build.sh \"$0\""}),
 ],
 "4": [
    ("T", None, "ds_set takes its triples from C as such", "a", TRIPLE, [(L, "pub fn ds_set(edit s: u8[96], p: u8[]) -> i32:\n	ships no memory, no extern\n	read rows = p as Triple[] else: return -1\n", "pub fn ds_set(edit s: u8[96], rows: Triple[]) -> i32:\n	ships no memory, no extern\n")] + LAWS4),
    ("W", None, "ds_pull clears the count in p", "a", CLEAR, [(L, "pub fn ds_pull(edit s: u8[96], p: u8[], edit q: u8[]) -> i32:", "pub fn ds_pull(edit s: u8[96], edit p: u8[], edit q: u8[]) -> i32:"),
        (L, "	if p.len < 2 + 9 * k: return -5\n", "	if p.len < 2 + 9 * k: return -5\n	p[0] = 0                                        // so nobody prints it twice\n"),
        (L, "	assert ds_pull(edit s, [1, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 1, 3], edit q) == 2\n", "	var order: u8[13] = [1, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 1, 3]\n	assert ds_pull(edit s, edit order, edit q) == 2\n"),
        (L, "law a_wrong_pull_changes_nothing(edit s: u8[96], p: u8[], edit q: u8[]):", "law a_wrong_pull_changes_nothing(edit s: u8[96], edit p: u8[], edit q: u8[]):"), (L, "ds_pull(edit s, p, edit q)", "ds_pull(edit s, edit p, edit q)")]),
    ("J", None, "size_t for uint32_t in door.c", "b", TRIPLE, [("door.c", "int32_t ds_set(uint8_t *s, const uint8_t *p, uint32_t n) {", "int32_t ds_set(uint8_t *s, const uint8_t *p, size_t n) {")]),
    ("S", None, "n and cap change places in door.c", "a", ["pull:01:2"], [("door.c", "core_pull((void *)s, p, n, q, cap)", "core_pull((void *)s, p, cap, q, n)")]),
    ("U", None, "the copy of the state is `unset`, and only the shuttles are copied", "a", GARBAGE, [(L, "	let was = d                                     // all moves and contributions go by what was there at the start\n", "	var was: Printer = unset                        // what was there at the start\n	was.shuttles = d.shuttles\n")]),
    ("E", None, "one hop less than the hop count, with -%", "c", LONG, [(L, "	for _ in 0..<u32(hops & 7):\n", "	at = d.pots[at].next & 31                       // the first hop\n	for _ in 0..<u64(hops & 7) -% 1:\n")]),
    ("K", 3, "pot 32 passes, and print_all uses it without its mask (two places)", "b", POT32, [(L, "if t.pot > 31:", "if t.pot > 32:"), (L, "let pot = d.shuttles[i].pot & 31", "let pot = d.shuttles[i].pot")]),
    ("P", None, "a 33rd pot, so a state of 98 bytes", "a", ["dip:0"], [(L, pots33(), None)]),
 ],
}
