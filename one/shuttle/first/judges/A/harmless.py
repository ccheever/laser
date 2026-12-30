"""The harmless versions. H1 to H3 are the three that were asked for: other names, other comments, functions in another order.
H4 and H5 are the other two of mistakes.md: an expression over several lines, and two independent initializations exchanged."""
import re

L = "shuttle.lsr"


def words(**new):
    """Other names, wherever they stand as a word. A field after a dot stays, a keyword (`sum Refused: …`) too, and so does `'s` in a comment."""
    def do(text):
        code = re.sub(r"//[^\n]*|/\*.*?\*/", "", text, flags=re.S)
        for a, b in new.items():
            its = r"(?<![\w.'])%s\b(?! [A-Z]\w*:)" % a
            assert re.search(its, code), a
            assert not re.search(r"\b%s\b" % b, code), b
            text = re.sub(its, b, text)
        return text
    return do


def comments(mark):
    """All comments are gone, and others are there, in other places."""
    def do(text):
        text = re.sub(r"[ \t]*//[^\n]*", "", text) if mark == "lsr" else re.sub(r"[ \t]*//[^\n]*|/\*.*?\*/", "", text, flags=re.S)
        out, n = [], 0
        for line in text.split("\n"):
            if re.match(r"(pub fn|fn|record|const|law|int32_t|#include)\b", line):
                n += 1
                out.append(["// Use this for one strip at a time. An unset pot has the tint 0.", "// raw bytes in, raw bytes out: wait for the answer before you open the next one",
                            "// extern callers share nothing (shared state is not allowed), and all tasks run at once"][n % 3])
            out.append(line + ("  // see SPEC.md" if line.strip() and n % 4 == 0 and not line.startswith(("#", "//")) and mark == "lsr" else ""))
        return "\n".join(out)
    return do


def order(text):
    """All functions of the file in the reverse order, each with the comment above it. Types, constants and laws stay where they are."""
    lines, blocks, at = text.split("\n"), [], []
    for line in lines:
        top = line and not line[0].isspace()
        if top and not line.startswith("//") and at and any(x and not x.startswith("//") for x in at) or top and line.startswith("//") and at and any(x and not x.startswith("//") for x in at):
            blocks.append(at)
            at = []
        at.append(line)
    blocks.append(at)
    is_fn = [any(re.match(r"(pub |inline )?fn ", x) for x in b) for b in blocks]
    fns = [b for b, f in zip(blocks, is_fn) if f][::-1]
    out = [fns.pop(0) if f else b for b, f in zip(blocks, is_fn)]
    text = "\n".join("\n".join(b) for b in out)
    return text


def c_order(text):
    """The three C functions in the reverse order."""
    parts = re.findall(r"^int32_t ds_\w+\(.*?^\}\n|^int32_t ds_\w+\([^\n]*\}\n", text, flags=re.S | re.M)
    assert len(parts) in (2, 3), parts
    first = min(text.index(p) for p in parts)
    last = max(text.index(p) + len(p) for p in parts)
    return text[:first] + "".join(p if p.endswith("\n\n") else p for p in parts[::-1]) + text[last:]


def one(text):
    return lambda t: (_ for _ in ()).throw(AssertionError()) if t.count(text[0]) != 1 else t.replace(*text)


changes = {
 "1": [
    ("H1", None, "other names, also of parameters", None, [], [(L, words(out="done", sum="all_lengths", moved="reached", fault="wrong_with", sound="right_ones", flaw="mistake_in", print="one_strip", why="reason", p="input", q="output", s="state_of", head="so_far"), None)]),
    ("H2", None, "other comments", None, [], [(L, comments("lsr"), None)]),
    ("H3", None, "the functions in the reverse order", None, [], [(L, order, None)]),
    ("H4", None, "an expression over several lines, with more parentheses", None, [], [(L, "	let head = 2 + 9 * k\n", "	let head = 2 +\n		(9 *\n			k)\n")]),
    ("H5", None, "two independent initializations exchanged", None, [], [(L, "	read rows = p[2..<head] as Strip[]\n	read pool = p[head..<p.len]\n", "	read pool = p[head..<p.len]\n	read rows = p[2..<head] as Strip[]\n")]),
 ],
 "2": [
    ("H1", None, "other names, also of parameters and in door.c", None, [], [(L, words(done="so_far", sum="all_lengths", behind="reached", wrong_strip="fault", wrong_setting="flaw", print="one_strip", rest="turned", p="input", q="output", s="state_of"), None),
        ("door.c", words(n="size", cap="room", p="input", q="output", s="state"), None)]),
    ("H2", None, "other comments, also in door.c", None, [], [(L, comments("lsr"), None), ("door.c", comments("c"), None)]),
    ("H3", None, "the functions in the reverse order, also in door.c", None, [], [(L, order, None), ("door.c", c_order, None)]),
    ("H4", None, "an expression over several lines, with more parentheses", None, [], [(L, "		if u64(x.from as u32) + u64(x.size as u32) > pool: return -7\n", "		if u64(x.from as u32) +\n				(u64(\n					x.size as u32)) > pool: return -7\n")]),
    ("H5", None, "two independent initializations exchanged", None, [], [(L, "	read strips = p[2..+9 * k] as Strip[]\n	read pool = p[2 + 9 * k..<p.len]\n", "	read pool = p[2 + 9 * k..<p.len]\n	read strips = p[2..+9 * k] as Strip[]\n")]),
 ],
 "3": [
    ("H1", None, "other names, also of parameters and in boundary.c", None, [], [(L, words(sum="all_lengths", moved="reached", wrong="flaw", strip="one_strip", checked="looked_at", printed="all_strips", summed="added", total="lengths_of", left="still", p="input", q="output", s="state_of", pool="ink"), None),
        ("boundary.c", words(n="size", cap="room", p="input", q="output", s="state"), None)]),
    ("H2", None, "other comments, also in boundary.c", None, [], [(L, comments("lsr"), None), ("boundary.c", comments("c"), None)]),
    ("H3", None, "the functions in the reverse order, also in boundary.c", None, [], [(L, order, None), ("boundary.c", c_order, None)]),
    ("H4", None, "an expression over several lines, with more parentheses", None, [], [(L, "	let size = 9 * u32(p[0..+2] as u16)\n", "	let size = 9 *\n		(u32(\n			p[0..+2] as u16))\n")]),
    ("H5", None, "two independent initializations exchanged", None, [], [(L, "	read rows = p[2..+size] as Row[]\n	read pool = p[2 + size..<p.len]\n", "	read pool = p[2 + size..<p.len]\n	read rows = p[2..+size] as Row[]\n")]),
 ],
 "4": [
    ("H1", None, "other names, also of parameters and in door.c", None, [], [(L, words(sum="all_lengths", moved="reached", fault="flaw", first_fault="first_flaw", strips_fault="strips_flaw", print="one_strip", print_all="all_strips", apply="store", why="reason", p="input", q="output", s="state_of", pool="ink"), None),
        ("door.c", words(n="size", cap="room", p="input", q="output", s="state"), None)]),
    ("H2", None, "other comments, also in door.c", None, [], [(L, comments("lsr"), None), ("door.c", comments("c"), None)]),
    ("H3", None, "the functions in the reverse order, also in door.c", None, [], [(L, order, None), ("door.c", c_order, None)]),
    ("H3b", None, "the functions in the reverse order, only in shuttle.lsr", None, [], [(L, order, None)]),
    ("H4", None, "an expression over several lines, with more parentheses", None, [], [(L, "		if u64(t.offset as u32) + n > pool: return -7\n", "		if u64(t.offset as u32) +\n				(n) > pool: return -7\n")]),
    ("H5", None, "two independent initializations exchanged", None, [], [(L, "	read strips = p[2..+9 * k] as Strip[]\n	read pool = p[2 + 9 * k..<p.len]\n", "	read pool = p[2 + 9 * k..<p.len]\n	read strips = p[2..+9 * k] as Strip[]\n")]),
 ],
}
