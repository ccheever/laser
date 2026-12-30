"""The habits themselves, one in a row: what the compiler says, what the line looks like, what to write for it, and why. habits.py is what looks them up. LLP 0068.040.001.

In what a line looks like, `<N>` is a name, `<P>` a place or a call, `<O>` the same or something in parentheses, `<E>` anything up to a `:`, `<A>` up to a comma, `<I>` all that stands in brackets, and
`<T>` a number type. A pattern sees no comment, and no letter of a text. In what to write, `{1}` is what the first pair of brackets has found, `{k}` a name that nobody has, and `{let}` is `var` if a
later line changes `new`. A function in its place gives the whole declaration. Without anything to write, nobody can say what was meant, but why it is wrong.

A reason that ends with `:` has the line behind it, and any other one says itself what to write."""
import re
from itertools import groupby
from math import gcd

from program import BITS, REALS, say

NAME = r"[A-Za-z_]\w*"
INSIDE = r"(?:[^()\[\]]|\((?:[^()\[\]]|\((?:[^()\[\]]|\([^()\[\]]*\)|\[[^()\[\]]*\])*\)|\[(?:[^()\[\]]|\([^()\[\]]*\))*\])*\)|\[(?:[^()\[\]]|\((?:[^()\[\]]|\([^()\[\]]*\))*\)|\[[^()\[\]]*\])*\])*"
WAY = rf"(?:\.{NAME}|\[{INSIDE}\]|\({INSIDE}\))*"
SHORT = {"<N>": NAME, "<P>": NAME + WAY, "<O>": rf"(?:(?:{NAME}|\({INSIDE}\)){WAY}|\d\w*)", "<I>": INSIDE, "<T>": r"(?:[ui](?:8|16|32|64)|f32|f64|bool)",
         "<E>": rf"(?:(?:[^:()\[\]]|\({INSIDE}\)|\[{INSIDE}\])+?)", "<A>": rf"(?:(?=\S)(?:[^,()\[\]]|\({INSIDE}\)|\[{INSIDE}\])+?)", "<S>": rf"(?:(?:[^;()\[\]]|\({INSIDE}\)|\[{INSIDE}\])*?)"}
quoted = r"\"(?:[^\"\\\n]|\\.)*\"|'(?:[^'\\\n]|\\.)+'"
QUOTED = re.compile(quoted)
LABELED = re.compile(r"\w+\s*:")                         # `x: 1` in a call
WRAPPED = re.compile(rf"\({INSIDE}\)")
BLOCK = re.compile(rf"\t*(?:(?:(?:pub\s+|inline\s+)?(?:fn|law)|(?:else\s+)?if|for|while)\b{SHORT['<E>']}:|else:|[A-Z]\w*(?:\({INSIDE}\))?(?:\s*,\s*[A-Z]\w*)*:|_:)\s+(?=\S)")     # what has its block behind it
SPACES = "what belongs to a block stands one tab further in, and here are spaces:"
STARRED = "a comment goes from `//` to the end of its line:"
ENDS = "for `}}` write nothing. A block ends where the lines go back:"
NOT = "for `!` write `not`:"
TOGETHER = "a function gives one value, so what belongs together goes into a record:"
BEGINS = "a new name begins with `let`, or with `var` if it changes:"
CHOICE = "a value that depends on something is `a if c else b`:"
GIVEN = "what a function gives stands behind `return`:"
LEAVING = "a loop has no name, and `break` leaves the one around it. To leave more of them, put them into a function and say `return`"
STEP = "a loop counts by one. For other steps `var {1} = {2}` stands above `while {1} < {3}:`, and `{1} += {4}` at its end"
STEPS = "^expected (?::|\\)), found|^for `"
BUILT_IN = "min|max|abs|sqrt|floor|ceil|trunc|nearest|rotl|copy|is_nan|is_finite|rounded|whole|hash|rank|alike|min_number|max_number"
PRINTS = r"print|println|printf|eprintln|puts|echo|log|debug|trace|dbg|console\.log|fmt\.Println"
BITS_OF = dict(count_ones="ones", popcount="ones", popcnt="ones", bit_count="ones", leading_zeros="leading", clz="leading", trailing_zeros="trailing", ctz="trailing", swap_bytes="reverse_bytes",
               bswap="reverse_bytes", rotate_left="rotl")


def margin(text):
    return text[:len(text) - len(text.lstrip())]


def plain(text):
    """A line without its comment, and with nothing in its texts. All that is left stands where it stood."""
    text = QUOTED.sub(lambda m: m[0][0] + "\1" * (len(m[0]) - 2) + m[0][0], text) if '"' in text or "'" in text else text
    return text.split("//", 1)[0].rstrip()


def split(text):
    """The parts of this between commas that stand in no bracket."""
    out, deep = [""], 0
    for c in text:
        deep += (c in "([{") - (c in ")]}")
        if c == "," and not deep:
            out.append("")
        else:
            out[-1] += c
    return [x.strip() for x in out if x.strip()]


def a(t):
    return f"an {t}" if t[0] in "if" else f"a {t}"


# What nobody can read.
def tabs(c, m):
    """A tab for each step, whichever width the author gives to one."""
    wide = [len(margin(x.text).expandtabs(4)) for x in c.piece if " " in margin(x.text) and x.text.strip()]
    step = gcd(*wide) if len(wide) > 1 else wide[0]
    step = step if step in (2, 3, 4) else 4 if step % 4 == 0 else 1
    return [x._replace(text="\t" * round(len(margin(x.text).replace("\t", " " * step)) / step) + x.text.lstrip(), why=(*x.why, SPACES)) if " " in margin(x.text) and x.text.strip() else x for x in c.piece]


def chosen(c, m):
    """`return match k:` and `let y = match k:`. Each arm does what was to be done with the match."""
    edge, begins, let, name, t, what = [c.text[a:b] if a >= 0 else "" for a, b in m.regs[1:]]
    begins, ends, arms = f"{name} = " if name else "return ", c.under(), []
    if let and not t:
        return "a `match` gives no value. So `var " + name + ": T` with its type stands above it, and each arm sets it, as in `" + (split_arm(c, c.k + 1) or "A:") + f" {name} = …`"
    piece = list(c.piece)
    for k in range(c.k + 1, ends):
        deep, arm = len(margin(piece[k].text)) - len(edge), re.match(rf"(\t*{SHORT['<E>']}:)\s*(.*)$", plain(piece[k].text))
        last = k + 1 == ends or len(margin(piece[k + 1].text)) == len(edge) + 1
        if deep == 1 and arm and arm[2] and not re.match(r"(?:return|pass|assert|break|continue)\b", arm[2]):
            piece[k] = piece[k]._replace(text=f"{arm[1]} {begins}{piece[k].text[arm.start(2):]}")
            arms.append(piece[k].text.strip())
        elif deep == 2 and last and piece[k].text.strip() and not re.match(r"\t*(?:return|pass|assert|break|continue)\b", piece[k].text):
            piece[k] = piece[k]._replace(text=margin(piece[k].text) + begins + piece[k].text.lstrip())
            arms.append(piece[k].text.strip())
    if arms:
        c.piece = piece
        first = f"var {name}: {t}`, then `" if let else ""
        return c.put((f"{edge}var {name}: {t}\n" if let else "") + f"{edge}match {what}", f"a `match` gives no value, so each arm {'sets it' if name else 'returns its own'}: `{first}match {what}` and in it `{'` and `'.join(arms[:2])}`")


def split_arm(c, k):
    return k < len(c.piece) and plain(c.piece[k].text).strip().split(":")[0] + ":"


def several(c, m):
    """`fn f() -> (u32, u32)`. Those who call it find the parts by the same names."""
    head, name, types, rest = [c.text[a:b] for a, b in m.regs[1:]]
    known, (record, parts) = c.file.several(name, types := split(types))
    rows = [", ".join(n for n, _ in xs) + f": {t}" for t, xs in groupby(zip(parts, types), lambda x: x[1])]
    return c.put(f"record {record}: {', '.join(rows)}\n" * (not known) + f"{head}{record}{rest}", TOGETHER)


def gives_several(c, m):
    """`return (x, y)` in such a function."""
    name = next((n for x in c.piece if (n := re.match(r"(?:\w+\s+)*?fn\s+(\w+)", x.text))), "  ")[1]
    record, parts = c.file.pairs.get(name, ("", ()))
    values = split(c.text[m.start(2):m.end(2)])
    if len(values) == len(parts):
        return c.put(f"{c.text[:m.start(2) - 1]}{record}({', '.join(f'{n}: {x}' for n, x in zip(parts, values))})", TOGETHER)


def taken_apart(c, m):
    """`let (a, b) = f(x)`"""
    edge, let, names, e = [c.text[a:b] for a, b in m.regs[1:]]
    names, p, f = split(names), c.free("p"), re.match(r"(?:try\s+)?(\w+)\(", e)
    values = split(e[1:-1] if WRAPPED.fullmatch(e) else e)
    if len(values) == len(names):
        return c.put("\n".join(f"{edge}{let} {n} = {x}" for n, x in zip(names, values)), "each name begins with a line of its own:")
    parts = c.file.pairs.get(f and f[1], ("", names))[1]
    return c.put(f"{edge}let {p} = {e}\n" + "\n".join(f"{edge}{let} {n} = {p}.{x}" for n, x in zip(names, parts) if n != "_"), "a function gives one value, and its parts have names:")


def noted(c, m):
    """`print(f"x is {x}")`"""
    out = []
    for x in split(c.text[m.start(3):m.end(3)]):
        out += [n.split(":")[0] for n in re.findall(r"\{([^{}]+)\}", x)] if re.match(r'f"', x) else [x]
    return c.put(f"{m[1]}note {', '.join(out)}", f"there is no function {m[2]}, and a `note` says what something is:")


def or_else(c, m):
    """`return f(x) or 0`, and with `let` or `var` the same"""
    e, other = [c.text[a:b] for a, b in m.regs[2:]]
    if not re.match(r"return\b", m[1]):
        return c.put(f"{c.text[:m.start(2)]}{e} else: {other}", "what a line gives if something in it fails stands behind its `else:`:")
    y = c.free("y")
    return c.above(m.start(2), m.end(), y, f"let {y} = {e} else: {other}", "what a line gives if something in it fails stands behind the `else:` of a `let`:")


def empty(c, m):
    """A block with nothing in it, or only a comment"""
    k = next((k for k in range(c.k - (not c.bare.endswith(":")), -1, -1) if plain(c.piece[k].text)), None)
    if k is None or re.match(r"(?:raw\s+)?(?:record|sum)\b", c.first()):
        return None
    x, below = c.piece[k], c.piece[k + 1:]
    head, deep = plain(x.text), len(margin(x.text))
    first = next((y.text for y in below if y.text.strip()), "")
    if head.endswith(":") and "->" not in head and (len(margin(first)) > deep and not plain(first) or not any(plain(y.text) for y in below)):
        return [*c.piece[:k], x._replace(text=f"{head} pass{x.text[len(head):]}", why=(*x.why, "a block that does nothing is `pass`:")), *below]


def filled(c, m):
    """`let xs = [0; 16]` and `[0] * 16`"""
    edge, name, t, x, n = [c.text[a:b] if a >= 0 else "" for a, b in m.regs[1:]]
    number = re.fullmatch(r"([\d.]+?)_?([uif]\d+)", x)
    x, kind = number.groups() if number else (x, "")
    t = re.sub(r"\[.*", "", t) or kind or ("u8" if x[0] == "'" else "f64" if "." in x else "bool" if x in ("true", "false") else "u32")
    if x in ("0", "0.0", "false") and re.fullmatch(r"\d\w*|[A-Z][A-Z\d_]*", n):
        return c.put(f"{edge}var {name}: {t}[{n}]", "an array begins with zeros:")
    return c.put(f"{edge}var {name}: {t}[+]\n{edge}{name}.add_many({n}, {x})", "a list of equal values begins empty:")


def up_to(c, m):
    """`'0'..='9'` and `1..=5`. An arm of a `match` takes no sum."""
    a_, b = c.text[m.start(1):m.end(1)], c.text[m.start(2):m.end(2)]
    if a_[0] == b[0] == "'" and len(a_) == len(b) == 3:
        new = f"{a_}..+{ord(b[1]) - ord(a_[1]) + 1}"
        return c.put(c.text[:m.start()] + new + c.text[m.end():len(c.bare)], "a piece says how many there are, or ends before its last one:")
    return a_[0] != "'" != b[0] and c.put(c.text[:m.start()] + f"{a_}..<{int(b) + 1}" + c.text[m.end():len(c.bare)], "`..<` ends before its last number, so for `..=` it is one more:") or None


def arm(c, m):
    """`K.A(n: x) | K.B:`"""
    edge, cases, rest = [c.text[a:b] for a, b in m.regs[1:]]
    whys = []
    for old, new, why in ((r"(?<![\w.])[A-Z]\w*\.(?=[A-Z])", "", "an arm says its case without the sum:"), (r"([(,]\s*)\w+\s*:\s*(?=\w+\s*[,)])", r"\1", "an arm has names for the parts in their order:"),
                          (r"\s*\|\s*", ", ", "between two cases stands a comma:")):
        cases, n = re.subn(old, new, cases)
        whys += [why] * bool(n)
    return c.put(edge + cases + rest, *whys) if whys else None


def typed(c, m):
    """`x u32` and `u32 x`, all in this line, which is a head or stands in a record"""
    if not (in_a_record(c, m) or re.match(r"(?:\w+\s+)*fn\b", c.bare)):
        return None
    known = re.compile(rf"(?:{SHORT['<T>']}|int|uint|long|float|double|char|usize|size_t|string|bool|[A-Z]\w*)(?:\[[^\]]*\])*")
    def one(m):
        edge, x, y = m.groups()
        return f"{edge}{y}: {x}" if known.fullmatch(x) else f"{edge}{x}: {y}" if known.fullmatch(y) else m[0]
    new = m.re.sub(one, c.text[:len(c.bare)])
    return c.put(new, "a name stands in front of its type, and a `:` between them:") if new != c.text[:len(c.bare)] else None


def named_parts(c, m):
    """`Pair(u32, u32)` in a sum"""
    types = split(m[2])
    names = ["n"] if len(types) == 1 else "abcdefghijklmnopqrstuvwxyz"
    return c.put(f"{c.text[:m.start(2)]}{', '.join(f'{n}: {t}' for n, t in zip(names, types))}{c.text[m.end(2):len(c.bare)]}", "each part of a case has a name:")


def in_a_record(c, m):
    return re.match(r"(?:raw\s+)?record\b", c.first())


def method(c, m):
    """`fn get(self)` in a record"""
    if in_a_record(c, m):
        return f"a function stands outside of the record and takes it like anything else, `fn {m[1]}(r: R)`, or `edit r: R` if it changes it. Then `r.{m[1]}()` calls it"


SELF = "there is no `self`. A function takes the record like anything else, `fn {1}(r: R)`, or `edit r: R` if it changes it. Then `r.{1}()` calls it"


def no_self(c, m):
    """`fn put(self, x: u32)` can be read: both are a `u32`."""
    head = re.match(rf"(?:pub\s+)?fn\s+({NAME})\s*\(\s*(?:edit\s+)?self\s*,", c.first())
    return head and SELF.replace("{1}", head[1])


def pattern(text):
    for short, long in SHORT.items():
        text = text.replace(short, long)
    return re.compile(text)


def rows(table):
    return [(re.compile(says), pattern(old), new, why) for says, old, new, why in table]


# These are never right, so once one of them is refused, all in this declaration are written anew.
EVERYWHERE = rows([
    ("", r"^(\t*)for\s+(<N>)\s+in\s+(?:(<S>)\s*>\s*\.\.\s*0|(?:reversed|rev)\s*\(\s*(?:0\s*\.\.<?|range\s*\()\s*(<S>)\)?\)|\(\s*0\s*\.\.<?\s*(<S>)\)\s*\.\s*rev\(\))\s*:\s*(.*)$",
     "{1}for {k} in 0..<{3}{4}{5}:\n{1}\tlet {2} = {3}{4}{5} - 1 - {k}\n{1}\t{6}", "`for` only counts up:"),
    ("", r"^(\t*)for\s*\(\s*(?:let\s+|var\s+|int\s+|auto\s+|mut\s+|usize\s+|<T>\s+)*(<N>)(?:\s*:\s*\w+)?\s*=\s*(<S>)\s*;\s*\2\s*<\s*(<S>)\s*;\s*(?:\2\s*\+\+|\+\+\s*\2|\2\s*\+=\s*1)\s*\)",
     "{1}for {2} in {3}..<{4}", "a loop that counts says from where and up to where:"),
    ("", r"((?:=|\breturn)\s*)if\s+([^{}]+?)\s*\{\s*([^{};]+?)\s*;?\s*\}\s*else\s*\{\s*([^{};]+?)\s*;?\s*\}\s*;?$", "{1}{3} if {2} else {4}", CHOICE),
    ("", r"^((?:\w+\s+)*?(?:fn|def|func|function|fun)\b<E>)\s*=>\s*([^{]*)$", "{1}: return {2}", GIVEN),
    ("", r"(?<![\w.])(<N>)!(?=[(\[])", "{1}", "there are no macros, so no `!` stands behind a name:"),
    ("", r"((?:[-+*/%&|^<>]|[=!]=)\s*)!\s*(?!=)(<O>)", "{1}(not {2})", NOT),
    ("", r"\s*([!=])==(?!=)\s*", " {1}= ", "for `{1}==` write `{1}=`:"),
    ("", r"!(?!=)\s*(?=[\w(])", "not ", NOT),
    ("", r"\s*&&\s*", " and ", "for `&&` write `and`:"),
    ("", r"\s*\|\|\s*(?!\s*[{\w]*\s*=>)", " or ", "for `||` write `or`:"),
    ("", r"\s*=>\s*(.*?),?$", ": {1}", "for `=>` write `:`:"),
    ("", r"(<P>)\[\s*\.\.\s*\]", "{1}", "all of it is the list itself:"),
    ("", r"(<P>)\[(<A>)\s*\.\.<?\s*\]", "{1}[{2}..<{1}.len]", "a piece says where it ends:"),
    ("", r"(?<=[\w)\]])\[\s*(\.\.[<+=]?)(?=[^\]\s])", "[0{1}", "a piece says where it begins:"),
    ("", r"\s*>>>\s*", " >> ", "there is no `>>>`. `>>` fills a `u32` with zeros, and keeps the sign of an `i32`:"),
    ("", r"('\x01+'|\b\d+)\s*\.\.=\s*('\x01+'|\d+\b)", up_to, ""),
    ("", r"\s*\.\.=\s*(<O>)", "..<{1} + 1", "`..<` ends before its last number, so for `..=` it is one more:"),
    ("", r"\s*\.\.(?![<+.=])\s*", "..<", "for `..` write `..<`:"),
    ("", r"(?<![\w.])([ui])(8|16|32|64)::(MAX|MIN|max_value\(\)|min_value\(\))", lambda c, m: largest(c, m), ""),
    ("", r"(<N>)::(?=[A-Za-z_])", "{1}.", "for `::` write `.`:"),
    ("", r"(?<!record )(?<!struct )(?<!sum )(?<!enum )(?<!class )\b([A-Z]\w*)\s*\{\s*([^{}]*:[^{}]*?),?\s*\}", "{1}({2})", "what has parts has round brackets around them:"),
    ("", r"^(\s*)\}\s*(?=(?:else|catch|finally)\b)", "{1}", ENDS),
    ("", r"^\s*\}[\s;,)]*$", "", ENDS),
    ("", r"\s*:?\s*\{\s*\}$", ": pass", "a block that does nothing is `pass`:"),
    ("", r"\s*\{\s*([^{}]*?)\s*;?\s*\}\s*;?$", ": {1}", "for `{{` write `:`, and nothing for `}}`:"),
    ("", r"\s*:?\s*\{$", ":", "for `{{` write `:`, and what belongs to it one tab further in:"),
    ("", r"^(<S>)\s*;$", "{1}", "for `;` write nothing at the end of a line:"),
    ("", r"^(\t*)((?:(?:pub|inline)\s+)?(?:fn|law)\b<E>:|(?:if|while|for|else)\b<E>?:)\s*(<S>\S)\s*;\s*(\S.*)$", "{1}{2}\n{1}\t{3}\n{1}\t{4}", "for `;` write a new line:"),
    ("", r"^(\t*)(<S>\S)\s*;\s*(\S.*)$", "{1}{2}\n{1}{3}", "for `;` write a new line:"),
    ("", r"^(\t*|.*:\s+)(<P>)\s*(?:(\+)\+|(-)-)$", "{1}{2} {3}{4}= 1", "there is no `{3}{4}{3}{4}`:"),
    ("", r"^(\t*|.*:\s+)(?:(\+)\+|(-)-)\s*(<P>)$", "{1}{4} {2}{3}= 1", "there is no `{2}{3}{2}{3}`:"),
    ("", r"^(\s*)#+(?!\[|include|define|if|end|pragma)\s*(.*)$", "{1}// {2}", STARRED),
    ("", r"\s+#+(?!\[)\s*(.*)$", "  // {1}", STARRED),
])

# And these only where a line cannot be read.
UNREAD = rows([
    ("here are spaces$", r"^", tabs, ""),
    ("found the end of the line$|^a block stands one tab further in$", r"^", empty, ""),
    # What a line begins with.
    ("", r"^(\t*)(elif|elsif|elseif)\b", "{1}else if", "`{2}` is `else if` here:"),
    ("", r"^(\t*)do\s*:?$", "{1}while true:", "a loop that asks at its end is a `while true:` with a `break`:"),
    ("", r"^(\t*)\}\s*while\s*(<E>)$", "{1}\tif not {2}: break", "a loop that asks at its end is a `while true:` with a `break`:"),
    ("", r"^(\t*)loop\s*(?=:|$)", "{1}while true", "`loop:` is `while true:` here:"),
    ("", r"^(\t*)while\s+let\s+(?:(?:Some|Ok|Fine)\s*\(\s*)?(?:mut\s+)?(<N>)\s*\)?\s*=\s*(<E>)\s*:\s*(.*)$", "{1}while true:\n{1}\tlet {2} = {3} else: break\n{1}\t{4}",
     "a loop that takes something in each turn is left where there is nothing more:"),
    ("found '='", r"^(\t+)(<N>(?:\s*,\s*<N>)*\s*:\s*[^=]*?)\s*=\s*.*$", lambda c, m: c.put(m[1] + m[2], "a part of a record has no value of its own. `P()` makes one of zeros, and anybody else says all:") if in_a_record(c, m) else None, ""),
    ("found 'let'", r"^(\t*(?:else\s+)?)if\s+let\s+(?:\w+\s*\(\s*)?(<N>)\s*\)?\s*=\s*(<E>)\s*:", None, "there is no `if let`. `let {2} = {3} else: return` says what happens if there is nothing, and `match {3}:` has an arm for each case"),
    ("^expected :, found", r"^(\t+)(let|var|val|pub|const|mut)\s+(<N>(?:\s*,\s*<N>)*\s*:.*)$",
     lambda c, m: c.put(m[1] + m[3], f"a part of a record has only its name and its type, and no `{m[2]}`:") if in_a_record(c, m) else None, ""),
    ("", r"^(\t+)(?:static\s+|final\s+)*const(?:expr)?\s+(?=<N>\s*[:=])", "{1}let ", "a constant stands outside of functions, and in here it is a `let`:"),
    ("", r"^(\t*)(?:let|var)\s+mut\b", "{1}var", "a name that changes begins with `var`:"),
    ("", r"^(\t+)(?:mut|mutable|val|auto|final|static)\s+(?P<new><N>)(?=\s*[:=])", "{1}{let} {new}", BEGINS),
    ("", r"^(\t+)(?P<new><N>)\s*:=\s*", "{1}{let} {new} = ", BEGINS),
    ("found ':'", r"^(\t+)(?!(?:let|var|read|edit)\b)(?P<new><N>)\s*:\s*(\w+(?:\[[^\]]*\])*)\s*=\s*", "{1}{let} {new}: {3} = ", BEGINS),
    ("", r"^(\t+)(<T>|int|uint|long|float|double|char|usize|size_t|string|String|str)\s+(?P<new><N>)\s*=\s*", "{1}{let} {new}: {2} = ", "a new name begins with `let`, and its type stands behind it:"),
    ("", r"^(\t*)switch\b", "{1}match", "`switch` is `match` here:"),
    ("", r"^(\t+)case\s+(?=\S.*:)", "{1}", "an arm begins with its case, without `case`:"),
    ("^expected (?::|`,` or `\\)`), found", r"^(\t+)((?:[A-Z]\w*\.)?[A-Z]\w*(?:\(<I>\))?(?:\s*[,|]\s*(?:[A-Z]\w*\.)?[A-Z]\w*(?:\(<I>\))?)*|(?:\d\w*|'\x01+')(?:\s*[,|]\s*(?:\d\w*|'\x01+'))+)(\s*:.*)$", arm, ""),
    ("", r"^(\t*)'?(?!else\b)[a-z]\w*\s*:\s*(?:for|while|loop)\b", None, LEAVING),
    ("", r"\b(?:break|continue)\s+'?[a-z]\w*$", None, LEAVING),
    ("", r"^(\t*)(?:defer|errdefer)\b", None, "there is no `defer`. `with m.hold(x):` undoes what `hold` did on every way out of its block, if `undone by drop(held)` stands in `hold`"),
    (STEPS, r"^\t*for\s+(<N>)\s+in\s+\(?\s*(<A>?)\s*\.\.<?\s*(<A>?)\s*\)?(?:\s+(?:step|by)\s+|\.step(?:_by)?\()(<A>?)\)?\s*:", None, STEP),
    ("", r"^(\t*|.*:\s+)(raise|throw)\s+(?:new\s+)?(?=\S)", "{1}return ", "for `{2}` write `return`, as a failure is given back:"),
    ("", rf"^(\t*|.*:\s+)({PRINTS})\s*\((.*\bf\".*)\)$", noted, ""),
    ("", r"^(\t*|.*:\s+)(print|echo|puts)\s+(?=[^\s(=:,.\[])", "{1}note ", "what says what something is, is a `note`:"),
    ("found '(?:catch|orelse)'", r"((?:\breturn|\b(?:let|var)\s+<N>(?:\s*:\s*[^=]+?)?\s*=)\s*)(<O>)\s+(?:catch|orelse)\s+(<I>)$", or_else, ""),
    ("found 'else'", r"(\breturn)\s+(<O>)\s+else\s*:\s*(\S.*)$", or_else, ""),
    ("found 'or'", r"^(\t+)(<N>)\s*:\s*(\w+(?:\[[^\]]*\])*)\s+or\s+(\w+)$", None, "only what a function gives can fail. A part of a record that may be missing is a sum of its own, such as `sum Maybe: Some(x: {3}), Nothing`"),
    ("", r"^(\t*)(try|catch|except|finally)\b[^:(]*(?:\(<I>\))?\s*:$", None, "there is no `{2}:`. What can fail says so in its type, `-> u32 or Fault`. `try f(x)` hands a failure on, and `let y = f(x) else: return` says what happens then"),
    # Declarations.
    ("^cannot read '[@#]", r"^(?:@|#\[).*$", "// {0}", "how a function is built stands in front of its `fn`, `pub` or `inline`, or in its first lines, `ships`. A test is a `law`"),
    ("", r"^(?:pub\s+)?(?:type|const)\s+(\w+)\s*=?\s*(?:packed\s+|extern\s+)?struct\b", "record {1}", "a `struct` is a `record` here, with its name behind that:"),
    ("", r"^(?:(?:pub|export)\s+)?(struct|class|interface)\b", "record", "`{1}` is `record` here:"),
    ("", r"^(?:(?:pub|export)\s+)?enum(?:\s+class)?\b", "sum", "`enum` is `sum` here:"),
    ("", r"^(?:pub|export)\s+(?=(?:record|sum|const|type|use|law)\b)", "", "only a function is `pub`. Whoever uses the file has the rest anyway:"),
    ("", r"^((?:(?:pub|public|private|export|inline|static|async)\s+)*)(def|func|function|fun|proc)\b", "{1}fn", "`{2}` is `fn` here:"),
    ("", r"^(export|public)\s+(?=(?:inline\s+)?fn\b)", "pub ", "`{1}` is `pub` here:"),
    ("", r"^(async|unsafe|private|protected|internal|static|override|virtual|final|const|public|export)\s+(?=(?:pub|inline|fn|def|func|function|fun|record|struct|class|sum|enum|const)\b)", "", "there is no `{1}`, and nothing in its place:"),
    ("", r"^(?:static|let|var|val|final|global)\b(?:\s+mut\b)?", "const", "outside of functions nothing changes, so what stands there is a `const`:"),
    ("", r"^from\s+(<N>)\s+import\b.*$", "use {1}", "`import` is `use` here, and it brings all names of the file:"),
    ("", r"^(import|include|using|require|mod)\b", "use", "`{1}` is `use` here:"),
    ("", r"^use\s+std\s*(?:\.|/)\s*", "use ", "the library needs no `std` in front:"),
    ("", r"^(use\s+<N>)\s*[./].*$", "{1}", "a `use` names a file, and all of its names are there then:"),
    ("", r"^\t+(?:pub\s+)?fn\s+(\w+)\s*\(", method, ""),
    ("found 'fn'", r"^\t+(?:(?:pub|inline)\s+)*fn\s+(<N>)", None, "a function stands outside of all others, at the edge, and what {1} needs from in here is handed to it"),
    ("", r"^(?:pub\s+)?fn\s+(<N>)\s*\(\s*(?:&\s*)?(?:mut\s+|edit\s+)?self\s*[,)]", None, SELF),
    ("found 'impl'", r"^impl\b", None, "there is no `impl`. A function stands by itself and takes the record like anything else, `fn get(r: R)`, and then `r.get()` calls it"),
    ("", r"^((?:(?:pub|inline|extern)\s+)?fn\s+<N>)\s*(?:<[^<>]*>|\[[^\[\]]*\])\s*(?=\()", "{1}", "a function doesn't list its types. One capital letter in what it takes stands for any type:"),
    ("^expected (?::|`,` or `\\)`), found", r"(?<=[(,])(\s*)(<N>)\s+(\w+(?:\[[^\]]*\])*)(?=\s*[,)])", typed, ""),
    ("^expected :, found", r"^(\t+)(\w+)\s+(\w+(?:\[[^\]]*\])*)$", typed, ""),
    ("^expected :, found '='", r"^((?:(?:pub|inline)\s+)?fn\b<E>)\s*=\s*([^=].*)$", "{1}: return {2}", GIVEN),
    ("", r"^((?:(?:pub|inline|extern)\s+)?fn\s+<N>\s*\(<I>\))\s*(?::|=>)?\s*(?!or\b)(\w+(?:\[[^\]]*\])*(?:\s+or\s+\w+)?)\s*:", "{1} -> {2}:", "what a function gives stands behind `->`:"),
    ("", r"^(sum\s+<N>)\s*=\s*\|?\s*", "{1}: ", "the cases of a sum stand behind a `:`:"),
    ("", r"^(sum\b[^|]*?)\s*\|\s*", "{1}, ", "between two cases stands a comma:"),
    ("found '[),\\[]'", r"\b([A-Z]\w*)\(\s*(\w+(?:\[[^\]]*\])*(?:\s*,\s*\w+(?:\[[^\]]*\])*)*)\s*\)(?=\s*(?:,|$))", named_parts, ""),
    ("", r"^((?:(?:pub|inline)\s+)?fn\s+(<N>)\s*\(<I>\)\s*->\s*)\((<I>)\)(.*)$", several, ""),
    ("", r"^(.*\breturn\s+)\((<I>)\)$", gives_several, ""),
    ("", r"^(\t*)(let|var)\s*\(((?:\s*<N>\s*,)+\s*<N>)\s*\)\s*=\s*(.*)$", taken_apart, ""),
    ("", r"^(\t*)(let)\s+((?:<N>\s*,\s*)+<N>)\s*=\s*(.*)$", taken_apart, ""),
    # What is lent, and types.
    ("found '='", r"(:\s*\w+(?:\[[^\]]*\])*)\s*=\s*<A>(?=[,)])", "{1}", "what a function takes has no value of its own, so each call says it:"),
    ("", r"(<N>)\s*:\s*(?:[&*]\s*mut\b|edit\b|mut\b|inout\b)\s*", "edit {1}: ", "what a function may change has `edit` in front of its name:"),
    ("", r"(?<=[(,])(\s*)mut\s+(?=<N>\s*:)", "{1}", "what a function is given doesn't change in there, unless it is lent with `edit`:"),
    ("", r"&\s*mut\s+(?=<N>)", "edit ", "what a function may change is lent with `edit`:"),
    ("", r"((?:\bin|\breturn|\bmatch|->|[(,=:])\s*)&\s*(?=[A-Za-z\[])", "{1}", "what is only read is lent without a sign:"),
    ("", r"(<N>)\s*:\s*\*\s*(?:const\s+)?(?=[A-Za-z])", "{1}: ", "there are no pointers. What is only read is lent without a sign, and what changes with `edit` in front of its name:"),
    ("", r"(?<=[\w\])])->(?!<T>\b)(?=[a-z_])", ".", "a part of something stands behind a `.`:"),
    ("found '\\*'", r"(^\t*|[(,=:]\s*|\b(?:return|if|and|or|not)\s+)\*\s*(?=<N>)", "{1}", "what is lent is used by its name, without a `*`:"),
    ("", r"\[\s*(<T>|[A-Z]\w*)\s*;\s*(\w+)\s*\]", "{1}[{2}]", "an array says how many it has behind its type:"),
    ("found '\\['", r"\[\s*(\w*)\s*\]\s*(<T>|[A-Z]\w*)\b", "{2}[{1}]", "brackets stand behind the type:"),
    ("found '\\['", r"(:\s*|->\s*)\[\s*(<T>|[A-Z]\w*)\s*\]", "{1}{2}[]", "brackets stand behind the type:"),
    ("", r"\b(?:Vec|List|vector|ArrayList|Array|list)\s*<\s*(\w+(?:\[[^\]]*\])*)\s*>", "{1}[+]", "a list that grows is a `T[+]`:"),
    ("", r"(?:\b(Option|Optional|Maybe|Result)\s*<\s*(\w+)[^<>]*>|\?\s*(<T>)\b|\b(<T>)\s*\?)", None,
     "what may be missing is `{2}{3}{4} or Fault`, where `sum Fault: Missing` is what went wrong. `return Fault.Missing` says so, and a value is just given back"),
    # Values.
    ("one thing to assert", r"^(.*?\bassert\s+)(.*?)\s*,\s*f?\"([^\"]*)\".*$", "{1}{2}  // {3}", "an `assert` takes no text, so what it is about stands behind `//`:"),
    ("", r"^(.*?\bassert)\s*\((.*?)\s*,\s*f?\"([^\"]*)\".*\)$", "{1} {2}  // {3}", "an `assert` takes no text, so what it is about stands behind `//`:"),
    ("", rf"^(\t*)((?:return|(let|var)\s+(<N>)(?:\s*:\s*(\w+(?:\[[^\]]*\])*))?\s*=))\s*match\b\s*(.*)$", lambda c, m: chosen(c, m), ""),
    ("found ','", r"^(\t*)(let|var)\s+(<N>\s*=\s*<A>)\s*,\s*(<N>\s*=\s*.*)$", "{1}{2} {3}\n{1}{2} {4}", "each name begins with a line of its own:"),
    ("", r"^(\t*)(<P>)\s*,\s*(<P>)\s*=\s*(<A>)\s*,\s*(<A>)$", "{1}let {k} = {4}\n{1}{3} = {5}\n{1}{2} = {k}", "one line sets one place:"),
    ("found '='", r"^(\t*)(<P>)\s*=\s*(<P>)\s*=\s*([^=].*)$", "{1}{3} = {4}\n{1}{2} = {3}", "one line sets one place:"),
    ("^expected a value, found 'if'", r"((?:=|\breturn)\s*)if\s+(<E>?)\s*(?::|\bthen\b)\s*(.*?)\s+else\s*:?\s*(.*)$", "{1}{3} if {2} else {4}", CHOICE),
    ("^for many equal values ", r"^(\t*)(?:let|var)\s+(<N>)(?:\s*:\s*([^=]+?))?\s*=\s*\[\s*([^\];]+?)\s*;\s*([^\]]+?)\s*\]$", filled, ""),
    ("", r"^(\t+)(?!(?:return|if|else|while|for|match)\b)(.*?)(<P>)(?:(\+)\+|(-)-)(?!\s*[\w(])(.*)$", "{1}{2}{3}{6}\n{1}{3} {4}{5}= 1", "there is no `{4}{5}{4}{5}`, so what counts has a line of its own:"),
    ("", r"^(\t+)(?!(?:return|if|else|while|for|match)\b)(.*?)(?:(\+)\+|(-)-)(<P>)(.*)$", "{1}{5} {3}{4}= 1\n{1}{2}{5}{6}", "there is no `{3}{4}{3}{4}`, so what counts has a line of its own:"),
    ("", r"(<P>)(\+\+|--)(?!\s*[\w(])|(\+\+|--)(<P>)", lambda c, m: f"there is no `{m[2] or m[3]}`, so what counts has a line of its own, `{m[1] or m[4]} {(m[2] or m[3])[0]}= 1`", ""),
    ("", r"^(.*?(?:=|\breturn\b|\())\s*([^?]*?)\s*\?\s*([^?:]*?)\s*:\s*(.*?)(\)?)$", "{1} {3} if {2} else {4}{5}", "for `a ? b : c` write `b if a else c`:"),
    ("", r"(<P>)[?!](?=\s*(?:$|[,)]))", "try {1}", "`try` hands a failure on, and stands in front:"),
    ("", r"(?<![\w.])(\d[\d_]*?|0x[\da-fA-F_]+?)_?<T>\b", "{1}", "a number has the type of what is next to it:"),
    ("", r"(<O>)\s*\*\*\s*2\b", "{1} * {1}", "there is no `**`:"),
    ("the end of the line, found", r"\(\s*(<T>)\s*\)\s*(<P>|\d\w*)", "{1}({2})", "what makes a number of another size is called like a function:"),
    ("", r"((?:\breturn|\b(?:let|var)\s+<N>(?:\s*:\s*[^=]+?)?\s*=)\s*)(<O>)\s+else\s*:?\s+(\S+)$", or_else, ""),
    ("", r"\bf\"", None, "a text has no values in it. A `note` takes several things, `note \"x\", x`, and `use text` writes them into a list, `out.add_all(\"x\")` and `out.add_number(x)`"),
    ("found 'for'", r"\[\s*(<E>)\s+for\s+(<N>)\s+in\s+(<E>)\s*\]", None, "a list is filled by a loop, `for {2} in {3}: out.add({1})`, where `var out: u32[+]` stands above it"),
    ("found 'in'", r"\b(<O>)\s+(?:not\s+)?in\s+(<P>)", None, "`in` belongs to `for`. Whether something is in a list, a loop finds out: `for y in {2}:` and in it `if y == {1}: …`"),
    ("found '>'", r"\s*<>\s*", " != ", "for `<>` write `!=`:"),
    ("found 'is'", r"\b(<P>)\s+is\s+(?:not\s+)?(?!None\b|True\b|False\b)(?:[A-Z]\w*\.)?([A-Z]\w*)", None, "which case something is asks a `match`: `match {1}:` and in it `{2}: …`"),
    ("found '(?:xor|mod|div)'", r"\s+(xor|mod|div)\s+", lambda c, m: c.put(f"{c.text[:m.start()]} {dict(xor='^', mod='%', div='/')[m[1]]} {c.text[m.end():len(c.bare)]}", f"for `{m[1]}` write `{dict(xor='^', mod='%', div='/')[m[1]]}`:"), ""),
    ("found 'is'", r"\s+is\s+not\s+", " != ", "for `is not` write `!=`:"),
    ("found 'is'", r"\s+is\s+", " == ", "for `is` write `==`:"),
    ("found '='", r"^(\t*(?:else\s+)?(?:if|while)\b[^=!<>]*?)\s*=\s*(?=[^=\s])", "{1} == ", "`=` sets something, and `==` compares:"),
    ("found '='", r"((?:\(|,)\s*<N>)\s*=\s*(?=[^=\s])", "{1}: ", "a part has a `:` behind its name:"),
    ("", r"\bnew\s+(?=[A-Z])", "", "a record is made without `new`:"),
    ("found ':'", r"(<P>)\[\s*(<A>)\s*:\s*\]", "{1}[{2}..<{1}.len]", "a piece is `x[a..<b]`:"),
    ("found ':'", r"(<P>)\[\s*(<A>)\s*:\s*(<A>)\s*\]", "{1}[{2}..<{3}]", "a piece is `x[a..<b]`:"),
    ("found ':'", r"(<P>)\[\s*:\s*(<A>)\s*\]", "{1}[0..<{2}]", "a piece is `x[a..<b]`:"),
    ("found ':'", r"(<P>)\[\s*:\s*\]", "{1}", "all of it is the list itself:"),
    ("", r"^(\t*for\s+)\(?\s*(<N>)\s*,\s*(<N>)\s*\)?(\s+in\s+)(?:enumerate\s*\(\s*(<P>)\s*\)|(<P>)\.iter\(\)\.enumerate\(\))\s*:", "{1}{3}, {2}{4}{5}{6}:", "a loop counts along by itself, and the number comes second:"),
    ("found '\\||found 'lambda'|found \\|", r"(?:\|[^|]*\||\blambda\b[^:]*:)", None, "a function has a name and is declared at the edge of the file, `fn less(a, b: u32) -> bool: return a < b`. Whoever takes one is given that name"),
    # How lines hang together.
    ("", r"^(\t*(?:else\s+)?(?:if|while))\s*\((<I>)\)\s+(?!and\b|or\b|if\b|then\b|do\b)([A-Za-z_].*)$", "{1} {2}: {3}", "behind what is asked stands a `:`:"),
    ("", r"^(\t*(?:else\s+)?if\b.*?)\s+then\b\s*:?\s*(.*)$", "{1}: {2}", "for `then` write `:`:"),
    ("", r"^(\t*(?:while|for)\b.*?)\s+do$", "{1}:", "for `do` write `:`:"),
    ("a new line, found", r"^((?:(?:pub|inline)\s+)?(?:fn|law)\b<E>:)\s*(?=(?:if|while|for|match)\b)(.*)$", "{1}\n\t{2}", "an `if` or a loop has a line of its own:"),
    ("a new line, found", r"^(\t*)((?:else\s+)?(?:if|while|for)\b<E>:|else:|<E>:)\s*(?=(?:if|while|for|match)\b)(.*)$", "{1}{2}\n{1}\t{3}", "an `if` or a loop has a line of its own:"),
    ("", r"^(\t*)((?:else\s+)?if\b<E>:\s*(?!let\b|var\b|read\b|edit\b)\S.*?)\s+(else\s*:.*|else\s+if\b.*|elif\b.*)$", "{1}{2}\n{1}{3}", "the `else:` of an `if` has a line of its own, and in here it would be for a check that fails:"),
    ("no block starts above it|^expected :, found", r"^(\t*(?:(?:pub|inline)\s+)?(?:fn|law|if|else|while|for|match|record|sum)\b(?:.*[^:,\s])?)$", "{1}:", "what has a block ends with a `:`:"),
    ("", r"^(.*\S)\s*,$", "{1}", "a line with a comma at its end goes on in the next one, and there is no more:"),
])


# What can be read and means nothing.
def alone(c, m, new):
    """The new part in parentheses, if something stands beside it that would take a part of it."""
    before, behind = c.bare[:m.start()].rstrip(), c.bare[m.end():].lstrip()
    return new if (not before or re.search(r"(?:[(,:=\[]|\breturn|\bif|\bwhile|\bnote|\bassert)$", before) and not before.endswith("==")) and re.match(r"$|[,):\]]", behind) else f"({new})"


def turned(x, had, t):
    """What makes a `t` of this `had`, and what else there is to say about it."""
    x_, x = x[1:-1] if WRAPPED.fullmatch(x) else x, x if re.fullmatch(SHORT["<O>"], x) else f"({x})"
    small = t in BITS and had in BITS and BITS[t] <= BITS[had]
    if had in REALS and t in BITS:
        return f"{t}(floor({x_}))", ", with `ceil`, `trunc` or `nearest` for another way to round"
    if t in REALS and had in BITS and BITS[had] > (32 if t == "f64" else 16):
        return f"{t}(rounded({x_}))", ""
    if small and BITS[t] == BITS[had]:
        return f"{t}({x_})", f", which stops if it doesn't fit, or `{x} as {t}` for the same bits"
    if small:
        low = f"u{BITS[t]}({x} & 0x{(1 << BITS[t]) - 1:x})" + f" as {t}" * (t[0] == "i")
        return f"{t}({x_})", f", which stops if it doesn't fit, or `{low}` for its low {'half' if BITS[t] * 2 == BITS[had] else f'{BITS[t]} bits'}"
    return f"{t}({x_})", ", which stops if it is negative" if t in BITS and t[0] == "u" and had[0] == "i" else ""


def cast(c, m):
    """`x as u32`, where the two have other sizes"""
    had, t = c.what.split(" ")[0], c.what.split(" ")[-3]
    if {had, t} <= {*BITS, *REALS} and (m := re.search(rf"({SHORT['<O>']})\s+as\s+{t}\b", c.bare)):
        new, more = turned(c.text[m.start(1):m.end(1)], had, t)
        return c.put(c.text[:m.start()] + new + c.text[m.end():len(c.bare)], f"{c.what}. To make {a(t)} of {a(had)} write `{new}`{more}")


def converted(c, m):
    """A number of another type than is wanted: all that a line gives, or something that is handed to a function"""
    if c.what.startswith("an element"):
        had = c.what.split(" ")[-1]
        t, spots, calls = "u64" if had.endswith("64") else "u32", [], re.finditer(rf"[\w)\]]\[({INSIDE})\]", c.bare)
    else:
        t, had = re.findall(r"\w+", c.what)[1::2]
        spots, calls = [m.span(1) for m in [re.search(rf"(?:\breturn\b|[^=!<>]=(?!=))\s*({SHORT['<E>']})$", c.bare)] if m], re.finditer(rf"\w\(({INSIDE})\)", c.bare)
    for call in calls:
        for part in re.finditer(rf"(?:^|,)\s*(?:\w+\s*:\s*)?({SHORT['<A>']})(?=\s*(?:,|$))", call[1]):
            spots.append((call.start(1) + part.start(1), call.start(1) + part.end(1)))
    for i, j in spots:
        new, more = turned(c.text[i:j], had, t)
        yield c.put(c.text[:i] + new + c.text[j:len(c.bare)], f"{c.what}. To make {a(t)} of {a(had)} write `{new}`{more}")


def together(c, m):
    """`x + y`, where the two are numbers of different types"""
    one, other = re.findall(r"\w+", c.what)[0:3:2]
    wide = lambda t: (t in REALS, REALS.get(t) or BITS.get(t, 0))
    for m in re.finditer(rf"(?=(?<![\w.)\]])({SHORT['<O>']})\s*(?:[-+*]%?|[/%&|^]|[<>]=?|[=!]=)\s*({SHORT['<O>']}))", c.bare):
        for k, had, t in sorted([(1, one, other), (2, other, one)], key=lambda x: wide(x[2]), reverse=True):
            if t != "bool" and not (had in REALS and t in BITS):
                new, more = turned(c.text[m.start(k):m.end(k)], had, t)
                yield c.put(c.text[:m.start(k)] + new + c.text[m.end(k):len(c.bare)], f"{one} and {other} do not go together. To make {a(t)} of {a(had)} write `{new}`{more}")


def with_its_sum(c, m):
    """`Wrong(why: x)` for `Command.Wrong(why: x)`"""
    case = re.search(r"no (?:type |function )?(\w+)", c.what)[1]
    sums = [(c.g.plan.written(n), dict((x[0], x[1]) for x in d[3])[case]) for n, d in c.g.decls.items() if d[0] == "enum" and any(x[0] == case for x in d[3])]
    said = [" ".join(x.text for x in c.piece[:2]), c.file.text]
    for name, parts in sorted(sums, key=lambda x: [not re.search(rf"\b{x[0]}\b", text) for text in said]):         # the one that the function speaks of, or the file
        spot = next((s for s in re.finditer(rf"(?<![\w.]){case}\b(?:\(({INSIDE})\))?", c.bare) if s.start() > len(margin(c.bare))), None)
        if not spot:
            return None
        args = split(c.text[spot.start(1):spot.end(1)]) if spot[1] else []
        args = [x if LABELED.match(x) else f"{n}: {x}" for x, (n, *_) in zip(args, parts)] if len(args) == len(parts) else args
        new = f"{name}.{case}" + f"({', '.join(args)})" * bool(args)
        return c.put(c.text[:spot.start()] + new + c.text[spot.end():len(c.bare)], f"{case} is a case of {name}, and whoever makes one says both: `{new}`")


def zero(g, t):
    """What to write for a value of this type that is nothing yet."""
    if isinstance(t, str) and t in g.decls:
        d, name = g.decls[t], g.plan.written(t)
        return f"{name}()" if d[0] == "struct" else next((f"{name}.{x[0]}" for x in d[3] if not x[1]), None) if d[0] == "enum" else None
    if isinstance(t, tuple) and t[0] in ("struct", "enum"):
        return zero(g, t[1])
    return "0" if t in BITS else "0.0" if t in REALS else "false" if t == "bool" else None


def made(c, m):
    """`P(a: x)` for a record that has more, and `P(x, y)`"""
    inner = c.inner.split(" ")[0]
    d, name = c.g.decls.get(inner, " "), c.g.plan.written(inner)
    spot = re.search(rf"\b{name}\(({INSIDE})\)", c.bare)
    if d[0] != "struct" or not spot:
        return None
    parts, args = [(n, t) for n, _, t in d[3] if n[0] != "_"], split(c.text[spot.start(1):spot.end(1)])
    if "also needs" in c.what:
        there = {x.split(":")[0].strip() for x in args}
        needed = [(n, zero(c.g, t)) for n, t in parts if n not in there and not (isinstance(t, tuple) and t[0] == "list")]
        if not needed or any(x is None for _, x in needed):
            return None
        new = f"{name}({', '.join([*args, *(f'{n}: {x}' for n, x in needed)])})"
        why = f"{name} also needs {', '.join(n for n, _ in needed)}: `{new}`. Only `{name}()` with nothing in it is all zeros"
    elif len(args) <= len(parts):
        new = f"{name}({', '.join(x if LABELED.match(x) else f'{n}: {x}' for x, (n, _) in zip(args, parts))})"
        why = f"{name} is a record, so each part has its name in front: `{new}`"
    else:
        return None
    return c.put(c.text[:spot.start()] + new + c.text[spot.end():len(c.bare)], why)


def renamed(c, m):
    """A name that is there already. This one gets another, up to the end of its block."""
    name, deep = c.what.split(" ")[0], len(margin(c.text))
    first = re.search(rf"\b(?:let|var|read|edit|in|for|,)\s+(?:edit\s+)?(?:\w+\s*,\s*)?({name})\b|[(,]\s*({name})\b", c.bare)
    if not first or not re.fullmatch(r"\w+", name):
        return None
    new, k = c.free(name), first.start(1 if first[1] else 2)
    def one(x):
        label = x.string[x.end():x.end() + 1] == ":" and re.search(r"[(,]\s*$", x.string[:x.start()])
        return x[0] if label else new
    use = re.compile(rf"(?<![\w.]){name}\b")
    binds = re.match(r"\t*(?:let|var|read|edit)\b", c.bare)
    here = c.text[:k] + new + (c.text[k + len(name):len(c.bare)] if binds else use.sub(one, c.text[k + len(name):len(c.bare)]))
    end = next((i for i in range(c.k + 1, len(c.piece)) if c.piece[i].text.strip() and len(margin(c.piece[i].text)) < deep + (not binds)), len(c.piece))
    c.piece = [*c.piece[:c.k + 1], *(x._replace(text=use.sub(one, x.text)) for x in c.piece[c.k + 1:end]), *c.piece[end:]]
    sets = re.match(r"\t*(?:let|var)\s+\w+(\s*=.*)$", c.bare)
    was = any(re.search(rf"\bvar\s+(?:\w+\s*,\s*)*{name}\b", plain(x.text)) for x in c.piece[:c.k])
    return c.put(here, f"{c.what}, and in a function a name means one thing. So this one needs another: `{shown(here)}`" + (f". Or `{name}{c.text[sets.start(1):sets.end(1)]}` changes the one that is there" if sets and was else ""))


def shown(text):
    """A line as a message has it: of a function in one line only what it does."""
    return re.sub(rf"^(?:(?:pub|inline)\s+)?(?:fn|law)\s+\w+\s*\({INSIDE}\)[^:]*:\s*(?=\S)", "", text.strip())


def own_arms(c, m):
    """`A(n), B(n): …`"""
    edge, cases, rest = [c.text[a:b] for a, b in m.regs[1:]]
    if len(cases := split(cases)) < 2:
        return None
    end, x = c.under(), c.piece[c.k]
    block = [] if rest.strip() else c.piece[c.k + 1:end]
    why = "a case whose parts get names stands alone, so each has an arm of its own: " + " and ".join(f"`{one}:{rest}`" for one in cases) + f", {'both' if len(cases) == 2 else 'all'} with this block" * bool(block)
    out = [y for i, one in enumerate(cases) for y in (x._replace(text=f"{edge}{one}:{rest}", why=(*x.why, why) if not i else ()), *(y._replace(why=y.why if not i else ()) for y in block))]
    return [*c.piece[:c.k], *out, *c.piece[end if block else c.k + 1:]]


def of_a_key(c, m):
    """`m[k] = v` and `m[k]`, where `m` is a map."""
    kind = re.match(r"(.*?Map)\[(.*)\] has no elements", c.what)
    maps = {n for f in c.g.texts for n in re.findall(r"\b(\w+)\s*:\s*(?:edit\s+)?(?:\w+_)?Map\[", f)}
    spots = [s for s in re.finditer(rf"({NAME}(?:\.{NAME}|\[\w+\])*)\[({INSIDE})\]", c.bare)]
    spots = [s for s in spots if s[1].split(".")[-1] in maps] or (spots if len(spots) == 1 else [])
    if not spots:
        return None
    s, nothing = spots[0], zero(c.g, split(kind[2])[-1])
    p, k = c.text[s.start(1):s.end(1)], c.text[s.start(2):s.end(2)]
    sets = re.match(r"\s*(\S*)=(?!=)\s*(.*)$", c.bare[s.end():])
    if sets and re.fullmatch(r"\t*|.*:\s+", c.bare[:s.start()]):
        value, op = c.text[s.end() + sets.start(2):s.end() + sets.end(2)], sets[1]
        new = f"{p}.set({k}, {value})" if not op else f"{p}.set({k}, {p}.get_or({k}, {nothing}) {op} {value})"
        return c.put(c.text[:s.start()] + new, f"{c.what} with a number. To set what belongs to a key write `{new}`")
    new = f"{p}.get_or({k}, {nothing})" if nothing else f"{p}.get({k})"
    return c.put(c.text[:s.start()] + new + c.text[s.end():len(c.bare)], f"{c.what} with a number. What belongs to a key is `{new}`" + (f", where `{nothing}` is for a key that isn't there" if nothing else ", or `Missing.NotThere`"))


def fails(c, m):
    """`-> u32 or fail`, and `fail` where it fails."""
    word, sums = m[1], [c.g.plan.written(n) for n, d in c.g.decls.items() if d[0] == "enum" and re.search(r"(?:Fault|Error|Failure)$", n) and d[3] and not d[3][0][1]]
    name, head = sums[0] if sums else "Fault", c.piece[c.k].text
    case = next((d[3][0][0] for n, d in c.g.decls.items() if sums and c.g.plan.written(n) == name), "Missing")
    declared = sums or any(x.text == f"sum {name}: {case}" for p in c.file.pieces for x in p)
    spot = re.compile(rf"\b(?:return\s+)?{word}(?:\({INSIDE}\)|\.\w+)?$")
    c.piece = [*c.piece[:c.k + 1], *(x._replace(text=spot.sub(f"return {name}.{case}", plain(x.text))) if spot.search(plain(x.text)) else x for x in c.piece[c.k + 1:])]
    new = re.sub(rf"\bor\s+{word}\b", f"or {name}", c.text[:len(c.bare)])
    new = spot.sub(f"return {name}.{case}", new) if re.search(r":\s*\S", new[new.rfind(")"):]) else new
    result = re.search(rf"([\w\[\]+]+\s+)?or {name}\b", new)
    return c.put(("" if declared else f"sum {name}: {case}\n") + new, f"there is no type {word}. What can go wrong is a case of a sum" + (f", `sum {name}: {case}`" if not declared else "") + f". Then this gives `{result[0]}`, and it fails with `return {name}.{case}`")


def letter(c, m):
    """`"a"` where one byte is wanted."""
    spot = next((s for s in re.finditer("\"\1{1,2}\"", c.bare) if re.fullmatch(r"\"(?:[ -!#-&(-\[\]-~]|\\[ntr0\\])\"", c.text[s.start():s.end()])), None)
    if not spot:
        return None
    one = f"'{c.text[spot.start() + 1:spot.end() - 1]}'"
    new = c.text[:spot.start()] + one + c.text[spot.end():len(c.bare)]
    part = re.search(rf"{SHORT['<O>']}\s*[=!]=\s*$", c.bare[:spot.start()])
    return c.put(new, f"{c.what}. One letter has other quotes, and `\"…\"` is a text: `{c.text[part.start():spot.start()] if part else ''}{one}`")


def built_in(c, m):
    """`x.min(y)`"""
    x, f, args = [c.text[a:b] for a, b in m.regs[1:]]
    new = f"{f}({', '.join([x[1:-1] if WRAPPED.fullmatch(x) else x, *split(args)])})"
    return c.put(c.text[:m.start()] + new + c.text[m.end():len(c.bare)], f"`{f}` is a function and no part of what it takes: `{new}`")


def wrapping(c, m):
    x, op, y = [c.text[a:b] for a, b in m.regs[1:]]
    new = f"{x} {dict(add='+%', sub='-%', mul='*%')[op]} {y}"
    return c.put(c.text[:m.start()] + alone(c, m, new) + c.text[m.end():len(c.bare)], f"what drops what doesn't fit is an operator: `{new}`")


def may_fail(c, m):
    """`let y = g(x)` and then `y + 1`, or `g(x) + 1`, where g can fail."""
    kind = re.search(r"([\w\[\]+]+) or (\w+)", c.what)
    other = zero(c.g, kind[1]) or "return"
    fails_too = re.search(r"\bor\s+\w+\s*:", c.first())
    for name in dict.fromkeys(re.findall(NAME, c.bare)):
        for k in range(c.k - 1, -1, -1):
            if x := re.match(rf"(\t*(?:let|var)\s+{name}\s*=\s*)(.*\))$", plain(c.piece[k].text)):
                text = c.piece[k].text[:x.end()]
                more = f", and `{x[1].strip()} try {text[x.start(2):]}` hands it on" if fails_too else ""
                c.piece = [*c.piece[:k], c.piece[k]._replace(text=f"{text} else: {other}"), *c.piece[k + 1:]]
                return c.put(c.text[:len(c.bare)], f"{c.what}. Whoever calls what can fail says what happens then: `{text.strip()} else: {other}`{more}")
    for x in re.finditer(rf"(?<![\w.])(\w+)\({INSIDE}\)", c.bare):
        if any(isinstance(d[4], tuple) and d[4][0] == "or" for d in c.named(x[1], ("fn", "pub"))) and not re.search(r"\btry\s+$", c.bare[:x.start()]):
            y = c.free("y")
            return c.above(x.start(), x.end(), y, f"let {y} = {c.text[x.start():x.end()]} else: {other}", f"{c.what}. Whoever calls what can fail says what happens then:")


def given(c, m):
    """`x + 1` as the last line of a block, where others give that back"""
    below = next((x.text for x in c.piece[c.k + 1:] if plain(x.text)), "")
    if "->" in c.first() and len(margin(below)) < len(margin(c.text)):
        yield c.put(f"{c.text[:m.start(2)]}return {c.text[m.start(2):m.end(2)]}", GIVEN)


def says_nothing(c, m):
    """`fn f(x: u32): return x + 1`. Which type it gives, the compiler says: the types that it takes come first."""
    h = next(k for k, x in enumerate(c.piece) if plain(x.text))
    head = re.match(rf"(?:(?:pub|inline)\s+)?fn\s+\w+\s*\({INSIDE}\)(?=\s*:)", c.piece[h].text)
    for t in dict.fromkeys([*re.findall(r":\s*(\w+)\s*[,)]", head[0]), "u32", "bool", "u64", "f64"]) if head else ():
        new = list(c.piece)
        new[h] = new[h]._replace(text=f"{head[0]} -> {t}{new[h].text[head.end():]}")
        new[c.k] = new[c.k]._replace(why=(*new[c.k].why, f"a function that gives something says so in its head: `{head[0]} -> {t}:`"))
        yield new


def stepped(c, m):
    """`for i in range(a, b, 2)`"""
    return STEP.replace("{1}", m[1]).replace("{2}", c.text[m.start(2):m.end(2)]).replace("{3}", c.text[m.start(3):m.end(3)]).replace("{4}", c.text[m.start(4):m.end(4)])


def fixed(c, m):
    """`y += 1` where y begins with `let`, or is what a loop goes through"""
    name = c.what.split(" ")[0]
    for x in reversed(c.piece[:c.k + 1]):
        if m := re.match(rf"\t*let\s+{name}\b.*", plain(x.text)):
            return f"{c.what}, as it begins with `let`. What changes is a `var`: `{re.sub(r'^let', 'var', m[0].strip())}`"
        if m := re.match(rf"\t*for\s+{name}\b(.*?\bin\s+{SHORT['<E>']}:)", plain(x.text)):
            return f"{c.what}, as the loop counts it. One that does it in another way is a `while`" if "..<" in m[1] and "[" not in m[1] else f"{c.what}. A loop that changes what it goes through says `edit`: `for edit {name}{m[1]}`"
    if "A `var` that begins with it can" in c.what:
        return f"{c.what}: `var {c.free(name)} = {name}`"


def lend(c, m):
    """`grow(xs)` for `grow(edit xs)`"""
    name = c.what.split(" ")[0]
    for x in re.finditer(rf"(?<![\w.])(\w+)\(({INSIDE})\)", c.bare):
        args = split(c.text[x.start(2):x.end(2)])
        k = next((k for d in c.named(x[1], ("fn", "pub", "extern")) for k, p in enumerate(d[3]) if p[:2] == ("edit", name)), None)
        if k is not None and k < len(args) and not re.match(r"edit\b", args[k]):
            new = f"{x[1]}({', '.join([*args[:k], 'edit ' + args[k], *args[k + 1:]])})"
            return c.put(c.text[:x.start()] + new + c.text[x.end():len(c.bare)], f"{x[1]} changes its {name}, so whoever lends it writes `edit`: `{new}`")


def size_of(c, m):
    """`size_of(T)`, where T may have no size at all"""
    if why := next((c.g.no_size((d[0], d[2])) for d in c.named(m[2], ("struct", "enum"))), ""):
        return f"there is no function {m[1]}. `size(…)` is how many bytes a type has, and {why}"
    return c.put(c.text[:m.start()] + f"size({m[2]})" + c.text[m.end():len(c.bare)], f"there is no function {m[1]}. How many bytes a type has is `size({m[2]})`")


def of_bits(c, m):
    """`x.count_ones()` and `popcount(x)`"""
    x, f, args = [c.text[a:b] for a, b in m.regs[1:]]
    new = f"{BITS_OF[f]}({', '.join([*([x[:-1]] if x else []), *split(args)])})"
    return c.put(c.text[:m.start()] + new + c.text[m.end():len(c.bare)], f"there is no {f}. It is called {BITS_OF[f]} here: `{new}`")


def begun(c, m):
    """`y = x`, and there is no y."""
    name = c.what.split(" ")[3]
    if m[2] == name:
        new = f"{c.begins(name)} {name} = {c.text[m.start(3):m.end(3)]}"
        return c.put(m[1] + new, f"{c.what.split('. ')[0]}. A new name begins with `let`, or with `var` if it changes: `{new}`")


def is_a_bool(c, m):
    """`if x & 1:`, where a number is asked for true or false. Any part of what is asked may be the number."""
    spots = [*re.finditer(rf"(?=(\b(?:if|while|assert|return|and|or|not)\b|[^=!<>]=)(?!\s*not\b)\s*((?:(?!\b(?:and|or|if|else)\b)(?:[^:()\[\]=<>,\1]|\({INSIDE}\)|\[{INSIDE}\]))+?)\s*(?:[:)]|$|\b(?:and|or|else)\b))", c.bare)]
    put = lambda i, j, new: c.text[:i] + new + c.text[j:len(c.bare)]
    for s in spots:
        new = f"{s[2]} {'==' if s[1] == 'not' else '!='} 0"
        yield c.put(put(s.start(1) if s[1] == "not" else s.start(2), s.end(2), new), f"{c.what}. A number is neither true nor false, so say what is asked: `{new}`")
    for s in (s for s in spots if s[1] == "not"):
        i, j = s.start(1), s.end(2)
        i, j = (i - 1, j + 1) if re.search(r"(?:^|[^\w)\]])\($", c.bare[:i]) and c.bare[j:j + 1] == ")" else (i, j)       # `~` needs no parentheses
        new = c.put(put(i, j, f"~{s[2]}"), f"{c.what}. `not` is for true and false, and all bits the other way round are `~{s[2]}`")
        new[c.k] = new[c.k]._replace(why=tuple(w for w in new[c.k].why if w != NOT))
        yield new


def largest(c, m):
    """`u32::MAX`, `u32.max_value()` and `UINT32_MAX`"""
    t, bits, most = "u" if m[1] in ("u", "UINT") else "i", int(m[2] or 32), m[3].upper()[:3] == "MAX"
    new = f"0x{(1 << bits - (t == 'i')) - 1:x}" if most else "0" if t == "u" else f"-0x{1 << bits - 1:x}"
    return c.put(c.text[:m.start()] + new + c.text[m.end():len(c.bare)], f"a type has no numbers of its own. The {'largest' if most else 'smallest'} {t}{bits} is `{new}`")


def as_array(c, m):
    """`let a = v as u8[16]` of a vector"""
    edge, name, v, t, n = [c.text[a:b] for a, b in m.regs[1:]]
    return c.put(f"{edge}var {name}: {t}[{n}]\n{edge}{name}[0..+{n}] = {v}", f"{c.what.split('. ')[0]}. One of its lanes is `{v}[0]`, and all of them go into an array by `var {name}: {t}[{n}]` and under it `{name}[0..+{n}] = {v}`")


OTHER_TYPES = {w: t for ws, t in [("usize size_t uint uint32_t unsigned Int UInt", "u32"), ("int int32_t isize ssize_t integer Integer", "i32"), ("long int64_t", "i64"), ("ulong uint64_t", "u64"), ("short int16_t", "i16"),
                                  ("char byte uint8_t uchar Byte Char", "u8"), ("float Float", "f32"), ("double Double", "f64"), ("boolean Bool Boolean _Bool", "bool")] for w in ws.split()}


def other_type(c, m):
    """`usize` and others that are called something else here"""
    had = c.what.split(" ")[4]
    text = had in ("str", "String", "string", "bytes", "Text", "text")
    lent = re.search(rf"\([^()]*\b{had}\b", c.bare) and re.match(r"(?:pub\s+|inline\s+)?(?:fn|law)\b", c.first())
    new = ("u8[]" if lent else "u8[+]") if text else OTHER_TYPES.get(had)
    if not new:
        return None
    line = re.sub(rf"(?<![\w.]){had}\b", new, c.text[:len(c.bare)])
    return c.put(line, f"there is no type {had}. " + (f"A text that is only looked at is a `u8[]`, and one that is kept a `u8[+]`: `{shown_head(line)}`" if text else f"Here it is `{new}`" + ", or `u64` if there can be more" * (new == "u32")))


def shown_head(text):
    """Only the first line of a function that stands in one."""
    head = re.match(rf"(?:(?:pub|inline)\s+)?(?:fn|law)\s+\w+\s*\({INSIDE}\)[^:]*:", text.strip())
    return head[0] if head else text.strip()


NOTHING = "there is no `{1}`. What may be missing is `u32 or Fault`, where `sum Fault: Missing` says what went wrong. `return Fault.Missing` says so, and `let y = f(x) else: …` what happens then"
MEANT = rows([
    (r"^\w+ has \d+ bytes, and \w+ has \d+$", r"\s+as\s+<T>\b", cast, ""),
    (r"^there is no (?:type \w+|function \w+|\w+ here)", r"", with_its_sum, ""),
    (r"^(?:u\d+ and u8\[\]|u8\[\] and u\d+) do not go together|^wanted u\d+, found u8\[\]", "\"\1{1,2}\"", letter, ""),
    (r" also needs | is a record, so each part ", r"", made, ""),
    (r"is already the name of something here$", r"", renamed, ""),
    (r"^a case with names stands alone$", r"^(\t+)(<E>):(.*)$", own_arms, ""),
    (r"Map\[.*\] has no elements$", r"\[", of_a_key, ""),
    (r"^there is no type (?:fail|error|Error|Err|err|none|None|null|nil|failure)$", r"\bor\s+(\w+)\b", fails, ""),
    (r"^there is no type (?:void|Void|unit|Unit|None|nil|nothing)$", r"\s*->\s*\w+\b", "", "a function that gives nothing says nothing about it:"),
    (r"^there is no type", r"", other_type, ""),
    (r"^an array needs a length that is known now", r"\b(?:list|List|Vec|vec|vector|Array|array)\[\s*(\w+(?:\[[^\]]*\])*)\s*\]", "{1}[+]", "a list that grows is a `T[+]`:"),
    (r"^(?:there is no type )?(?:HashMap|Dict|dict|map|HashTable|unordered_map)\b", r"", None, "{what}. `use map` brings `Map[K, V]`"),
    # Functions that are something else here.
    (r"^there is no function len\b", r"(?<![\w.])len\(\s*(<O>)\s*\)", "{1}.len", "there is no function len. How many there are is `{1}.len`"),
    (r"^there is no function size", r"(?<![\w.])(sizeof|size_of|sizeOf|size_of_val)\s*\(\s*(<I>)\s*\)", size_of, ""),
    (r"^there is no function", rf"(?<![\w.])()({'|'.join(BITS_OF)})\((<I>)\)", of_bits, ""),
    (r"^there is no function", rf"(<O>\.)({'|'.join(BITS_OF)})\((<I>)\)", of_bits, ""),
    (r"^there is no function pow\b", r"\bpow\(\s*(<A>)\s*,\s*2\s*\)", "{1} * {1}", "there is no function pow:"),
    (r"^there is no function pow\b", r"(<O>)\.pow\(\s*2\s*\)", "{1} * {1}", "there is no function pow:"),
    (r"^there is no function clamp\b", r"(<O>)\.clamp\(\s*(<A>)\s*,\s*(<A>)\s*\)", "min(max({1}, {2}), {3})", "there is no function clamp:"),
    (r"^there is no function is_", r"(<O>)\.is_(?:ok|some)\(\)", "fine({1})", "whether something has not failed is `fine(…)`:"),
    (r"^there is no function is_", r"(<O>)\.is_(?:err|none)\(\)", "not fine({1})", "whether something has failed is `not fine(…)`:"),
    (r"^there is no function (?:contains|includes)\b", r"(<O>)\.(?:contains|includes)\((<I>)\)", None, "{what}. Whether something is in a list, a loop finds out: `for y in {1}:` and in it `if y == {2}: …`"),
    (r"^there is no function sorted\b", r"\bsorted\(\s*(<A>)\s*\)", None, "{what}. `use sort` brings one that sorts a list where it lies, `sort(edit xs)`, and `copy({1})` makes another list first"),
    (r"^there is no function sum\b", r"\bsum\(\s*(<P>)\s*\)|(<P>)\.sum\(\)", None, "{what}. A loop adds up: `for x in {1}{2}: all += x`, where `var all: u64 = 0` stands above it"),
    (r"^(?:min|max) takes 2$", r"\b(min|max)\(\s*(<P>)\s*\)", None, "{what}. That of a list a loop finds: `for x in {2}: best = {1}(best, x)`, where `var best = {2}[0]` stands above it"),
    (r"^there is no function (?:to_string|toString|str|string|String|itoa|format|sprintf|repr)\b", r"", None, "{what}. `use text` writes numbers into a text, `out.add_number(x)`, where `var out: u8[+]` stands above it"),
    (r"^there is no function", rf"^(\t*|.*:\s+)({PRINTS})\s*\((<I>)\)$", "{1}note {3}", "there is no function {2}. What something is says a `note`:"),
    (r"^there is no function assert", r"\bassert\w*\(\s*(<A>)\s*,\s*(<A>)\s*(?:,.*)?\)$", "assert {1} == {2}", "what has to be so is no function here: `assert {1} == {2}`"),
    (r"^there is no function (?:panic|abort|unreachable|todo|unimplemented|fatal|exit|die|fail)", r"\b(\w+)\(<I>\)$", "assert false", "there is no function {1}. What stops the program is `assert false`"),
    (r"^there is no function (?:push|append)", r"\b(append|push|push_back)\(\s*(?:edit\s+)?(<A>)\s*,\s*(<I>)\)", "{2}.add({3})", "there is no function {1}. What makes a list longer is `{2}.add({3})`"),
    (r"^there is no function (?:int|uint|float|double|long)", r"(?<![\w.])(int|uint|float|double|long)\(", lambda c, m: c.put(re.sub(rf"(?<![\w.]){m[1]}\(", OTHER_TYPES.get(m[1], "u32") + "(", c.text[:len(c.bare)]),
     f"there is no function {m[1]}. Here it is `{OTHER_TYPES.get(m[1], 'u32')}({c.text[m.end():].split(')')[0]})`, and other sizes go the same way"), ""),
    (r"^there is no function (?:Some|Ok|Just|Err)", r"(?<![\w.])(Some|Ok|Just|Err)\((<I>)\)", "{2}", "there is no function {1}. A value and a failure are both just given back:"),
    (r"^there is no function (?:range|xrange)", r"^(\t*)for\s+(<N>)\s+in\s+x?range\(\s*(<A>?)\s*-\s*1\s*,\s*-\s*1\s*,\s*-\s*1\s*\)\s*:\s*(.*)$",
     "{1}for {k} in 0..<{3}:\n{1}\tlet {2} = {3} - 1 - {k}\n{1}\t{4}", "`for` only counts up:"),
    (r"^there is no function (?:range|xrange)", r"^\t*for\s+(<N>)\s+in\s+x?range\(\s*(<A>)\s*,\s*(<A>)\s*,\s*(<A>)\s*\)", stepped, ""),
    (r"^there is no function (?:range|xrange)", r"\bx?range\(\s*(<A>)\s*,\s*(<A>)\s*\)", "{1}..<{2}", "there is no function range. A loop counts with `..<`:"),
    (r"^there is no function (?:range|xrange)", r"\bx?range\(\s*(<A>)\s*\)", "0..<{1}", "there is no function range. A loop counts with `..<`:"),
    (r"^there is no function enumerate", r"\bfor\s+(<N>)\s*,\s*(<N>)\s+in\s+enumerate\(\s*(<P>)\s*\)", "for {2}, {1} in {3}", "there is no function enumerate. A loop counts along by itself, and the number comes second:"),
    # Names behind a dot.
    (r"^a list has add, .* and no", r"\.(?:push|append|push_back|emplace_back)\(", ".add(", "{what}:"),
    (r"^a list has add, .* and no", r"\.(?:extend|extend_from_slice|append_all|concat|addAll|push_all)\(", ".add_all(", "{what}:"),
    (r"^a list has add, .* and no", r"\.truncate\(", ".cut(", "{what}:"),
    (r"^a list has add, .* and no", r"\.clear\(\)", ".cut(0)", "{what}:"),
    (r"^a list has add, .* and no", r"\.(?:reserve|with_capacity)\(", ".room(", "{what}:"),
    (r"^a list has add, .* and no|^there is no function|^this cannot be called$|^there is no \w+ for", r"(<O>)\.(?:is_empty|isEmpty|empty)\(\)", "{1}.len == 0", "there is nothing in it if `{1}.len == 0`"),
    (r"^there is no \w+ for .*Map\[", r"(<O>)\.(?:len|size|count|length)\(\)", "{1}.entries.len", "a map keeps its entries in a list, so there are `{1}.entries.len`"),
    (r"^a list has add, .* and no|^there is no function|^this cannot be called$", r"(<O>)\.(?:len|length|size|count)\(\)", "{1}.len", "how many there are is no function:"),
    (r" has no (?:length|size|count)$", r"(<O>)\.(?:length|size|count)\b(?!\()", "{1}.len", "how many there are is `len`:"),
    (r"^a list has add, .* and no|^there is no function|^this cannot be called$", r"(<O>)\.(?:iter|into_iter|as_slice|as_bytes|as_ref|borrow|collect|items)\(\)", "{1}", "a loop goes through the list itself:"),
    (r"^a list has add, .* and no|^there is no function|^this cannot be called$", r"\bfor\s+(<N>)\s+in\s+(<O>)\.iter_mut\(\)", "for edit {1} in {2}", "a loop that changes what it goes through says `edit`:"),
    (r"^a list has add, .* and no|^there is no function|^this cannot be called$", r"(<O>)\.(?:clone|to_vec|to_owned|cloned|copied|dup)\(\)", "copy({1})", "what makes another one is `copy({1})`"),
    (r"^a list has add, .* and no", r"(<O>)\.(?:last|back)\(\)", "{1}[{1}.len - 1]", "the last one is `{1}[{1}.len - 1]`"),
    (r"^a list has add, .* and no", r"(<O>)\.(?:first|front)\(\)", "{1}[0]", "the first one is `{1}[0]`"),
    (r"^there is no function|^this cannot be called$", rf"(<O>)\.({BUILT_IN})\((<I>)\)", built_in, ""),
    (r"^there is no function|^this cannot be called$", r"(<O>)\.wrapping_(add|sub|mul)\((<I>)\)", wrapping, ""),
    (r"^there is no function|^this cannot be called$", r"(<O>)\.(?:unwrap|expect|unwrap_or_default)\(", None, "there is no `unwrap`. `let y = {1} else: 0` goes on with another value if it fails, and `try {1}` hands the failure on"),
    (r"^there is no function|^this cannot be called$", r"((?:\breturn|\b(?:let|var)\s+<N>(?:\s*:\s*[^=]+?)?\s*=)\s*)(<O>)\.unwrap_or\((<I>)\)$", or_else, ""),
    (r"^there is no function reversed$", r"^(\t*)for\s+(<N>)\s+in\s+reversed\((<P>)\)\s*:\s*(.*)$", "{1}for {k} in 0..<{3}.len:\n{1}\tlet {2} = {3}[{3}.len - 1 - {k}]\n{1}\t{4}",
     "a loop only counts up, so whoever goes through a list from its end turns the number round:"),
    (r" has Fine, Failed, and no (?:Ok|Some|Err|Error)$", r"^(\t*)(Ok|Some|Err|Error)\b", lambda c, m: c.put(m[1] + {"Ok": "Fine", "Some": "Fine"}.get(m[2], "Failed") + c.text[m.end():len(c.bare)], "what went well is `Fine` here, and what didn't is `Failed`:"), ""),
    (r"^this can fail\. Say", r"^(\t*|.*:\s+)(<P>)$", None, "this can fail. `try {2}` hands the failure on, `let _ = {2} else: …` says what to do then, and `assert fine({2})` stops there"),
    (r"^wanted bool, found .* or \w+$", r"((?:\breturn|\b(?:let|var)\s+<N>(?:\s*:\s*[^=]+?)?\s*=)\s*)(<O>)\s+or\s+(\S+)$", or_else, ""),
    (r"^wanted ([^ ]+), found \1 or \w+$|^([^ ]+) or \w+ and \2 do not go together$|^([^ ]+) and \3 or \w+ do not go together$", r"", may_fail, ""),
    # Values.
    (r"^this does nothing$|^\w+ has no negative numbers$", r"^(\t*|.*:\s+)(?:--\s*(<P>)|(<P>)\s*--)$", "{1}{2}{3} -= 1", "there is no `--`:"),
    (r"^this does nothing$", r"^(\t*|.*:\s+)(<E>)$", given, ""),
    (r"^a return needs a value exactly if the function gives one$", r"\breturn\s+\S", says_nothing, ""),
    (r"^an array has at least one element$", r"^\t*(?:let|var)\s+(<N>)\s*:\s*(\w+\[\w+\])\s*=\s*\[\s*\]$", None, "{what}. `var {1}: {2}` begins with zeros"),
    (r"^an array has at least one element$", r"^\t*(?:let|var)\s+(<N>)\b.*\[\s*\]$", None, "{what}. A list that begins empty says only its type, as in `var {1}: u32[+]`"),
    (r" and u\d+ do not go together$", r"^(\t*)(?:let|var)\s+(<N>)(?:\s*:\s*([^=]+?))?\s*=\s*\[\s*([^\],;]+?)\s*\]\s*\*\s*(<O>)$", filled, ""),
    (r"^wanted u8\[\], found u\d+$", r"'(\x01{2,})'", lambda c, m: c.put(c.text[:m.start()] + f'"{c.text[m.start(1):m.end(1)]}"' + c.text[m.end():len(c.bare)], "a text has double quotes, and between single ones stand the bytes of a number:"), ""),
    (r"^\+ takes words, not .*\[", r"", None, "{what}. What makes a list or a text longer is `out.add_all(x)`, where `var out: u8[+]` stands above it"),
    (r" is only lent, so nothing can keep it$", r"\b(\w+)\[\]", None, "{what}. A list of its own can be kept, `{1}[+]`, and `copy(x)` makes one"),
    (r"^\w+\.\w+ has \d+ parts?$", r"\b(<P>)\s*[=!]=\s*(?:<N>\.)?([A-Z]\w*)", None, "{what}, so which case it is asks a `match`: `match {1}:` and in it `{2}(…): …`"),
    (r"^wanted (?:[uif]\d+), found (?:[uif]\d+|bool)$", r"", converted, ""),
    (r"^(?:[uif]\d+|bool) and (?:[uif]\d+|bool) do not go together", r"", together, ""),
    (r"^wanted (\w+)\[\+\], found \1\[\]", r"^(.*\breturn\s+)(<E>)$",
     lambda c, m: c.put(f"{c.text[:m.end(1)]}copy({c.text[m.start(2):m.end(2)]})", "`copy` makes one:" if c.piece[c.k].why else f"{c.what.split('. ')[0]}. `copy` makes a list of its own:"), ""),
    (r"^\w+ has no \w+$|may not change", r"\bself\b", no_self, ""),
    (r"^\w+ may not change(?:$|, because )", r"", fixed, ""),
    (r"^\w+ may change, so write `edit`$", r"\(", lend, ""),
    (r"^a loan cannot be given back$", r"->\s*(\w+)\[\]", "-> {1}[+]", "{what}, but a list of its own can:"),
    (r"^(?:min|max) takes 2$", r"\b(min|max)\(\s*(<A>)\s*,\s*(<A>)\s*,\s*(<A>)\s*\)", "{1}({1}({2}, {3}), {4})", "{what}:"),
    (r"^\w+ takes a float, not [ui]\d+$", r"\b(sqrt|floor|ceil|trunc|nearest)\((<I>)\)", "{1}(f64({2}))", "{what}:"),
    (r"^only words can be seen as other words, and bool", r"(<O>)\s+as\s+([ui]\d+)\b", "{2}({1})", "a `bool` has no bytes to be seen in another way: `{2}({1})` makes a number of it, 0 or 1"),
    (r"^only words can be seen as other words, and bool", r"(<O>)\s+as\s+bool\b", "{1} != 0", "a number is neither true nor false, so say what is asked: `{1} != 0`"),
    (r"^there is no (\w+) here", r"^(\t+)(<N>)\s*=\s*(?!=)(.*)$", begun, ""),
    (r"^there is no (?:True|False) here", r"\b(True|False)\b", lambda c, m: c.put(re.sub(r"\b(True|False)\b", lambda x: x[0].lower(), c.text[:len(c.bare)]), "`true` and `false` begin with a small letter:"), ""),
    (r"^there is no (?:None|null|nil|nullptr|NULL|undefined) here|^null is a file", r"\b(None|null|nil|nullptr|NULL|undefined)\b", None, NOTHING),
    (r"^there is no [uif]\d+ here", r"(?<![\w.])([ui])(8|16|32|64)\.(MAX_VALUE|MIN_VALUE|MAX|MIN|max|min)\b(?:\(\))?", largest, ""),
    (r"^there is no U?INT\d*_M", r"\b(U?INT)(8|16|32|64|)_(MAX|MIN)\b", largest, ""),
    (r"^-1 does not fit u\d+$", r"-\s*1\b", lambda c, m: (lambda new: c.put(c.text[:m.start()] + new + c.text[m.end():len(c.bare)], f"{c.what}. The largest one is `{new}`"))(f"0x{(1 << int(c.what.split('u')[1])) - 1:x}"), ""),
    (r"^wanted bool, found [ui]\d+$", r"", is_a_bool, ""),
    (r"^an element has an unsigned number", r"(<P>)\[\s*-\s*(\d+)\s*\]", "{1}[{1}.len - {2}]", "{what}. Counted from the end it is `{1}[{1}.len - {2}]`"),
    (r"^an element has an unsigned number, not [if]\d+$", r"", converted, ""),
    (r" would be a loan\. Say", r"^(\t*|.*:\s+)var\s+(<N>)\s*(?:=)\s*(.*)$", "{1}var {2} = copy({3})", "{2} would be a loan. To look at it, say `read {2} = {3}`, and to change it `var {2} = copy({3})`"),
    (r" would be a loan\. Say", r"^(\t*|.*:\s+)let\s+(<N>)\s*(?:=)\s*(.*)$", "{1}read {2} = {3}", "{2} would be a loan, and those are names for a place: `read {2} = {3}`"),
    (r"^`_` is a gap in", r"(?:,\s*_\s*:\s*<A>(?=[,)])|(?<=\()\s*_\s*:\s*<A>(?:,\s*|(?=\))))", "", "{what}:"),
    (r"cannot be seen as \w+\[\d+\]", r"^(\t*)(?:let|var|read)\s+(<N>)(?:\s*:\s*[\w\[\]]+)?\s*=\s*(<O>)\s+as\s+(\w+)\[(\d+)\]$", as_array, ""),
    (r"^this is no number that is known now|, and no (?:default|else|otherwise)$", r"^(\t+)(default|else|otherwise)\s*:", "{1}_:", "the arm for all others is `_:`:"),
])
