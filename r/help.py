"""An answer out of the guide: python3 -B laser.py help WORD …

It looks through the first page, the guide, the library, the options and the messages of the compiler, and says what fits best and where that stands, in at most 250 words.
There is no list of answers to look after. The files are read when somebody asks, so what is written there can be found, and nothing else can. LLP 0068.040.000."""
import re
import sys
from collections import Counter, namedtuple
from functools import lru_cache
from math import log
from pathlib import Path

HERE = Path(__file__).resolve().parent
MOST, PIECE = 250, 75                                       # so many words has an answer, and a piece of it
Piece = namedtuple("Piece", "path at under head text code")  # `head` is what it is called: a name, the first cell of a row, the bold words at its start. `code` stands beside it

WORD = re.compile(r"(?<![\w-])--?[a-z][\w-]*|[^\W_]\w*(?:'\w+)?|[-+*/%&|^<>=!~.?\\@$]+")
SENTENCE = re.compile(r"(?:(?<=[.?!])|(?<=[.?!]\*))\s+(?=[A-Z`*(\"'“…])")
LITERAL = re.compile(r'"""(?:[^"\\]|\\.|"(?!""))*"""|#[^\n]*|"((?:[^"\\\n]|\\.)*)"|\'((?:[^\'\\\n]|\\.)*)\'|(\n)', re.S)
SMALL = set("a an the is are was be to of in on it its i my me do does did can how what why when which that this there and or not no with if from at as by for so".split())


def flat(text):
    return " ".join(text.split())


# What there is to find.

def pages():
    return [HERE / "README.md", *sorted((HERE / "guide").glob("*.md"))]


def of_page(path):
    """The paragraphs, points and rows of a page, each with the code that follows it, and each line of that code which has a remark."""
    out, under, lines, code, name = [], "", path.read_text().split("\n"), None, path.relative_to(HERE).as_posix()

    def add(at, text, code=""):
        named = re.match(r"\*\*.+?\*\*|(?:`[^`]+`(?:, | and | or )?)+", text)
        out.append(Piece(name, at, under, named[0] if named else "", text, code))

    begun, words = 0, []
    for i, line in enumerate([*lines, ""], 1):
        fence, bare = line.startswith("```"), line.strip()
        if code is not None:
            if not fence:
                code.append(line)
                continue
            above = out[-1] if out and out[-1].under == under and not out[-1].code and i - len(code) - out[-1].at < 12 else None
            block, start = "\n".join(code), i - len(code)
            if above and above.text.endswith(":"):
                out[-1] = above._replace(code=block)
            else:
                add(start, "", block)
            for k, x in enumerate(code):
                if "// " in x and not x.strip().startswith("//"):
                    out.append(Piece(name, start + k, under, "", x.partition("// ")[2], x.partition("//")[0].rstrip()))
            code = None
            continue
        starts = re.match(r"\s*(?:[-*]|\d+\.) ", line)
        if words and (not bare or fence or starts or line[0] in "|#<"):
            add(begun, flat(" ".join(words)))
            words = []
        if fence:
            code = []
        elif line.startswith("#"):
            under = line.lstrip("# ")
        elif line.startswith("|"):
            first, *rest = [x.strip() for x in re.split(r"(?<!\\)\|", bare.strip("|"))]
            if first.strip("- ") or "".join(rest).strip("- "):
                out.append(Piece(name, i, under, first, " | ".join([first, *rest]), ""))
        elif bare and not line.startswith("<"):
            begun = begun if words else i
            words.append(line[starts.end():] if starts else line)
    return out


def of_library(path):
    """The head of a file, and of all in it that is for others, with what stands beside or above it."""
    name, lines, out = path.relative_to(HERE).as_posix(), path.read_text().split("\n"), []
    top = [x[2:] for x in lines[:next(i for i, x in enumerate(lines) if not x.startswith("//"))]]
    offered = {x for t in top if t.startswith(" For others:") for x in re.findall(r"\w+", t)}
    out.append(Piece(name, 1, f"use {path.stem}", path.stem, flat(" ".join(t for t in top if t[0] == " ")), "\n".join(t[1:] for t in top if t[0] == "\t")))
    for i, line in enumerate(lines):
        m = re.match(r"(?:inline )?(?:fn|record|sum|const) (\w+)", line)
        if m and m[1] in offered:
            head, _, said = line.partition("//")
            before = lines[i - 1][2:] if lines[i - 1].startswith("//") else ""
            head = re.sub(r"^(.*?[\w\])]:) .*", r"\1", head.rstrip()) if "fn " in head else head.rstrip()
            parts = [x for x in lines[i + 1:i + 9]][:next((k for k, x in enumerate(lines[i + 1:i + 9]) if not x.startswith("\t")), 8)] if line.startswith("record") else []
            out.append(Piece(name, i + 1, f"use {path.stem}", m[1], flat(f"{before} {said}"), "\n".join([head, *parts])))
    return out


def of_options():
    """The commands and the options, as `laser.py --help` has them."""
    path = HERE / "laser.py"
    text = path.read_text()
    line = lambda m: text.count("\n", 0, m.start()) + 1
    for m in re.finditer(r"^    python3 -B laser\.py (([\w-]+).*?)   +(.+)$", text, re.M):
        yield Piece("laser.py", line(m), "commands", m[2], f"`{flat(m[1])}`: {m[3]}", "")
    for m in re.finditer(r'\.add_argument\("(-[\w-]+)"(?:[^\n]*?metavar="([^"]+)")?[^\n]*?help="((?:[^"\\]|\\.)+)"', text):
        yield Piece("laser.py", line(m), "options", m[1], f"`{m[1]}{' ' * bool(m[2])}{m[2] or ''}`: {m[3]}", "")


def of_messages(path):
    """What the compiler says: all sentences in a line of it are one piece. Where it puts in a word of the program there is a `…`."""
    here, at = [], 1
    for m in LITERAL.finditer(path.read_text() + "\n"):
        if m[3]:
            if any(sentence(x) for x in here):
                yield Piece(path.name, at, "messages", "", " / ".join(x for x in here if " " in x), "")
            here, at = [], at + 1
        elif m[1] or m[2]:
            text = (m[1] or m[2]).replace("{{", "\1").replace("}}", "\2")
            while (less := re.sub(r"\{[^{}]*\}", "…", text)) != text:
                text = less
            here.append(flat(text.replace("\1", "{").replace("\2", "}").replace("\\n", " ").replace('\\"', '"').replace("\\\\", "\\")))
        else:
            at += m[0].count("\n")


def sentence(text):
    words = text.split()
    return len(words) >= 5 and sum(x.strip("(\"',.:;?!)`").isalpha() for x in words) >= .6 * len(words)


def pieces():
    out = [x for p in pages() for x in of_page(p)]
    out += [x for p in sorted((HERE / "std").glob("*.lsr")) for x in of_library(p)]
    out += of_options()
    return out + [x for p in sorted(HERE.glob("*.py")) if p.name != "help.py" for x in of_messages(p)]


# Which of it fits.

def words(text):
    return [x.lower() for x in WORD.findall(text) if x not in (".", "-", "?", "!", "...")]


@lru_cache(None)
def stem(word):
    word = re.sub(r"(?<=\w\w)(?:ies|ied)$", "y", word)
    word = re.sub(r"(?<=\w\w\w)(?:ing|ed|es|s)$", "", word)
    return re.sub(r"(?<=\w\w)(\w)\1$", r"\1", re.sub(r"(?<=\w\w)e$", "", word))


def parts(word):
    return {x.lower() for x in re.findall(r"[A-Z]?[a-z]+|\d+", word)} if len(word) > 3 else {word.lower()}


def alike(asked, word):
    """How much a word is the one that was asked for: 1 if it is, less if it has another ending, is a part of it, or has it as a part."""
    low = asked.lower()
    if low == word:
        return 1
    if low.lstrip("-") == word.lstrip("-") or stem(low) == stem(word):
        return .8
    if len(low) > 2 and low in re.split(r"[_-]+", word):
        return .5
    if len(word) > 2 and word in parts(asked):
        return .4
    return .25 * (len(low) > 3 and low in word)


def fitting(asked, all_):
    """The pieces with a word of the question, the best first, and how good each is. A rare word says more than a frequent one, a name more than a sentence, and words that stand side by side as they were asked more than the same ones apart."""
    fields = [[(words(x.head), 3), (words(x.text), 1), (words(x.under), .5), (words(x.code), .7)] for x in all_]
    there = Counter(w for f in fields for w in {w for ws, _ in f for w in ws})
    near = {q: {w: a for w in there if (a := alike(q, w))} for q in asked}
    many = {q: sum(any(w in near[q] for ws, _ in f for w in ws) for f in fields) for q in asked}
    rare = {q: log(1 + len(all_) / (1 + many[q])) * (.3 if q.lower() in SMALL else 1) for q in asked}
    size = sum(len(ws) for f in fields for ws, _ in f) / len(fields)
    out = []
    for x, f in zip(all_, fields):
        long = .6 + .4 * sum(len(ws) for ws, _ in f) / size
        good = 0
        for q in rare:
            much = sum(k * sum(near[q].get(w, 0) for w in ws) for ws, k in f)
            good += rare[q] * much / (much + long)
        for a, b in zip(asked, asked[1:]):
            if any(near[a].get(v, 0) > .7 and near[b].get(w, 0) > .7 for ws, _ in f for v, w in zip(ws, ws[1:])):
                good += .5 * min(rare[a], rare[b])
        if good:
            out.append((good, x))
    return sorted(out, key=lambda x: -x[0]), [q for q in rare if not many[q]]


# What is said.

def short(piece, asked, most):
    """The text, or the sentences of it that have most to do with the question."""
    if len(piece.text.split()) <= most:
        return piece.text
    lines = []
    for x in SENTENCE.split(piece.text):
        if lines and lines[-1].count("`") % 2:
            lines[-1] += " " + x
        else:
            lines.append(x)
    good = [sum(max((alike(q, w) for w in words(x)), default=0) for q in asked if q.lower() not in SMALL) for x in lines]
    first = last = good.index(max(good))
    size = lambda a, b: sum(len(x.split()) for x in lines[a:b + 1])
    while size(first, last) < most and (first or last + 1 < len(lines)):
        if last + 1 < len(lines) and size(first, last + 1) <= most:
            last += 1
        elif first and size(first - 1, last) <= most:
            first -= 1
        else:
            break
    return "… " * bool(first) + " ".join(lines[first:last + 1]) + " …" * (last + 1 < len(lines))


def beside(code, asked):
    """At most ten lines of code: those with a word of the question and what is around them."""
    lines = code.split("\n")
    if len(lines) > 10:
        good = [sum(max((alike(q, w) for w in words(x)), default=0) for q in asked) for x in lines]
        first = max(range(len(lines) - 9), key=lambda i: sum(good[i:i + 10]))
        lines = lines[first:first + 10]
    return "\n".join(re.sub(r"\s{2,}//", "  //", x) for x in lines)


def answer(asked):
    good, unknown = fitting(asked, pieces())
    if not good:
        return ""
    said, left, had = [f"Nothing here says {', '.join(unknown)}."] * bool(unknown), MOST - 3 - len(unknown), set()
    for g, x in good:
        if g < .3 * good[0][0] or left < 12:
            break
        text, code = short(x, asked, min(PIECE, left - 8)), beside(x.code, asked) if x.code else ""
        if flat(text + code) in had:
            continue
        had.add(flat(text + code))
        one = "\n".join(y for y in (f"{x.path}:{x.at} ({x.under})", "  " + text if text else "", re.sub(r"(?m)^", "    ", code) if code else "") if y)
        if (n := len(one.split())) <= left:
            said.append(one)
            left -= n
    return "\n".join(said)


def subjects():
    """Ten lines: what the pages are about."""
    named = [(p, re.findall(r"^##? (.+)$", p.read_text(), re.M)) for p in pages()]
    first, rest = named[0], sorted(named[1:], key=lambda x: -len(x[1]))
    out = ["python3 -B laser.py help WORD …   what the guide, the library and the messages say about that, in at most 250 words",
           f"README.md: {', '.join(first[1][1:])}"]
    out += [f"guide/{p.name}: {', '.join(heads[1:])}" for p, heads in sorted(rest[:7])]
    return [*out, f"Also in guide/: {', '.join(p.stem for p, _ in sorted(rest[7:]))}. In the library: {', '.join(p.stem for p in sorted((HERE / 'std').glob('*.lsr')))}"]


def main(args):
    asked = re.findall(WORD, " ".join(args))
    if not args:
        return print("\n".join(subjects()))
    if text := answer(asked):
        return print(text)
    return print(f"Nothing here says {' '.join(args)}. `help` alone lists the subjects", file=sys.stderr) or 1
