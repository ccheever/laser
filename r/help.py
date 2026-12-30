"""An answer out of the guide: python3 -B laser.py help WORD …

It looks through the first page, the guide, the library, the options and the messages of the compiler, and says what fits best and where that stands, in at most 250 words.
There is no list of answers to look after. The files are read when somebody asks, so what is written there can be found, and nothing else can. LLP 0068.040.000."""
import re
from collections import namedtuple
from difflib import get_close_matches
from functools import lru_cache
from math import log
from pathlib import Path

HERE = Path(__file__).resolve().parent
# @ref LLP 0068.040.000#what-changes — asking has to cost less than reading the page.
MOST, FIRST, PIECE = 250, 90, 40                            # so many words has an answer, about so many the best piece of it, and each of the others
Piece = namedtuple("Piece", "path at under head text code")  # `text` has its sentences, `head` what they are about: a name, the first cell of a row, the bold words at the start. `code` stands beside them

WORD = re.compile(r"(?<![\w-])--?[a-z][\w-]*|[^\W_]\w*(?:'\w+)?|[-+*/%&|^<>=!~.?\\@$#]+")
END = re.compile(r"(?:(?<=[.?!])|(?<=[.?!]\*)|(?<=[.?!]\*\*))\s+(?=[A-Z`*(\"'“…])")
LITERAL = re.compile(r'"""(?:[^"\\]|\\.|"(?!""))*"""|#[^\n]*|"((?:[^"\\\n]|\\.)*)"|\'((?:[^\'\\\n]|\\.)*)\'|(\n)', re.S)
SMALL = set("a an the is are was be to of in on it its i my me do does did can how what why when which that this there and or not no with if from at as by for so mean means should would could will have has you we".split())


def flat(text):
    return " ".join(text.split())


def sentences(text):
    out = []
    for x in END.split(flat(text)):
        if out and out[-1].count("`") % 2:                  # that was inside of a piece of code
            out[-1] += " " + x
        elif x:
            out.append(x)
    return tuple(out)


# What there is to find.

def pages():
    return [HERE / "README.md", *sorted((HERE / "guide").glob("*.md"))]


@lru_cache(None)
def for_authors():
    """A page that the first page doesn't name is for whoever works on the compiler, and counts half."""
    return {"README.md", *re.findall(r"\((guide/[\w-]+\.md)", (HERE / "README.md").read_text())}


def of_page(path):
    """The paragraphs, points and rows of a page, each with the code that follows it, and each line of that code which has a remark."""
    out, under, code, words, begun, name = [], "", None, [], 0, path.relative_to(HERE).as_posix()

    def add(at, text, code=""):
        named = re.match(r"\*\*.+?\*\*|(?:`[^`]+`(?:, | and | or )?)+", text)
        out.append(Piece(name, at, under, named[0] if named else "", sentences(text), code))

    for i, line in enumerate([*path.read_text().split("\n"), ""], 1):
        bare = line.strip()
        fence = bare.startswith("```")
        if code is not None and not fence:
            code.append(line)
        elif fence and code is not None:
            start = i - len(code)
            if out and out[-1].under == under and out[-1].text and out[-1].text[-1].endswith(":") and not out[-1].code:
                out[-1] = out[-1]._replace(code="\n".join(code))
            else:
                add(start, "", "\n".join(code))
            out += [Piece(name, start + k, under, x.split()[0], (y,), x.rstrip()) for k, line in enumerate(code) for x, _, y in [line.partition("// ")] if y and x.strip()]
            code = None
        else:
            starts = re.match(r"\s*(?:[-*]|\d+\.) ", line)
            if words and (not bare or fence or starts or line[0] in "|#<"):
                add(begun, " ".join(words))
                words = []
            if fence:
                code = []
            elif line.startswith("#"):
                under = line.lstrip("# ")
            elif line.startswith("|"):
                first, *rest = [x.strip().replace("\\|", "|") for x in re.split(r"(?<!\\)\|", bare.strip("|"))]
                if first.strip("- "):
                    out.append(Piece(name, i, under, first, sentences(" | ".join([first, *rest])), ""))
            elif bare and not line.startswith("<"):
                begun = begun if words else i
                words.append(line[starts.end():] if starts else line)
    return out


def of_library(path):
    """The head of a file, and of all in it that is for others, with what stands beside or above it."""
    name, lines, under = path.relative_to(HERE).as_posix(), path.read_text().split("\n"), f"use {path.stem}"
    top = [x[2:] for x in lines[:next(i for i, x in enumerate(lines) if not x.startswith("//"))]]
    offered = {x for t in top if t.startswith(" For others:") for x in re.findall(r"\w+", t)}
    out = [Piece(name, 1, under, path.stem, sentences(" ".join(t for t in top if t[0] == " ")), "\n".join(t[1:] for t in top if t[0] == "\t"))]
    for i, line in enumerate(lines):
        m = re.match(r"(?:inline )?(fn|record|sum|const) (\w+)", line)
        if m and m[2] in offered:
            head, _, said = line.partition("//")
            if m[1] == "fn":
                head = re.match(r"[^(]*\((?:[^()]|\([^()]*\))*\)[^:]*:?", head)[0]
            fields = lines[i + 1:i + 7] if m[1] == "record" else []
            fields = fields[:next((k for k, x in enumerate(fields) if not x.startswith("\t")), 6)]
            above = lines[i - 1][2:] if lines[i - 1].startswith("//") else ""
            out.append(Piece(name, i + 1, under, m[2], sentences(f"{above} {said}"), "\n".join([head.rstrip(), *fields])))
    return out


def of_options():
    """The commands and the options, as `laser.py --help` has them."""
    text = (HERE / "laser.py").read_text()
    line = lambda m: text.count("\n", 0, m.start()) + 1
    for m in re.finditer(r"^    python3 -B laser\.py (([\w-]+).*?)   +(.+)$", text, re.M):
        yield Piece("laser.py", line(m), "commands", m[2], (f"`{flat(m[1])}`: {m[3]}",), "")
    for m in re.finditer(r'\.add_argument\("(-[\w-]+)"(?:[^\n]*?metavar="([^"]+)")?[^\n]*?help="((?:[^"\\]|\\.)+)"', text):
        yield Piece("laser.py", line(m), "options", m[1], (f"`{m[1]}{' ' * bool(m[2])}{m[2] or ''}`: {m[3]}",), "")


def of_messages(path):
    """What the compiler says: all sentences in a line of it are one piece. Where it puts in a word of the program there is a `…`."""
    here, at = [], 1
    for m in LITERAL.finditer(re.sub(r"(?m)^.*\.add_argument\(.*$", "", path.read_text()) + "\n"):
        if m[3]:
            if any(is_sentence(x) for x in here):
                yield Piece(path.name, at, "messages", "", tuple(x for x in here if " " in x), "")
            here, at = [], at + 1
        elif m[1] or m[2]:
            text = (m[1] or m[2]).replace("{{", "\1").replace("}}", "\2")
            while (less := re.sub(r"\{[^{}]*\}", "…", text)) != text:
                text = less
            here.append(flat(text.replace("\1", "{").replace("\2", "}").replace("\\n", " ").replace('\\"', '"').replace("\\\\", "\\")))
        else:
            at += m[0].count("\n")


def is_sentence(text):
    """Is it for a reader, and no pattern and no list of names?"""
    words = [x.strip("(\"',.:;?!)`") for x in text.split()]
    return len(words) >= 5 and sum(x.isalpha() for x in words) >= .6 * len(words) and not {"a", "an", "the", "is", "are", "and", "to", "of", "no", "not", "it", "here"}.isdisjoint(words)


def pieces():
    out = [x for p in pages() for x in of_page(p)]
    out += [x for p in sorted((HERE / "std").glob("*.lsr")) for x in of_library(p)]
    out += of_options()
    return out + [x for p in sorted(HERE.glob("*.py")) if p.name != "help.py" for x in of_messages(p)]


# Which of it fits.

@lru_cache(None)
def words(text):
    return tuple(x for x in WORD.findall(text) if x not in (".", "-", "?", "!", "...", "#", "**", "*"))


@lru_cache(None)
def stem(word):
    word = re.sub(r"(?<=\w\w)(?:ies|ied)$", "y", word)
    word = re.sub(r"(?<=\w\w\w)(?:ing|ed|es|s)$", "", word)
    return re.sub(r"(?<=\w\w)(\w)\1$", r"\1", re.sub(r"(?<=\w\w)e$", "", word))


def alike(asked, word):
    """How much a word is the one that was asked for: 1 if it is, less if only its capitals or its ending differ, or if the one is a part of it."""
    if asked == word:
        return 1
    asked, word = asked.lower(), word.lower()
    if asked == word:
        return .9
    if stem(asked) == stem(word):
        return .8
    if asked.lstrip("-") == word.lstrip("-") or len(asked) > 2 and asked in re.split(r"[_-]+", word):
        return .5
    return .25 * (len(asked) > 3 and (word.startswith(asked) or word.endswith(asked)))


@lru_cache(None)
def looked_at(piece, i):
    """The words of a sentence and of what belongs to it, and how much one of them counts there: a name and the first cell of a row more than a sentence, and a word in code more than another one, most of all
    if it is called there."""
    text = piece.text[i] if piece.text else ""
    code = " ".join(text.split("`")[1::2])
    return ((words(piece.head), 3), (words(text), 1), (words(code), .7), (re.findall(r"(?<!fn )\b(\w+)\(", code), 1),
            (words(piece.under), .25), (words(piece.code), .5), (words(" ".join(piece.text)) if len(piece.text) > 1 else [], .3))


@lru_cache(None)
def all_words(all_):
    """Each sentence of the pieces with the words that count for it, these words as a set, and all that there are."""
    units = [(x, i, looked_at(x, i)) for x in all_ for i in range(max(1, len(x.text)))]
    had = [{w for ws, _ in f for w in ws} for _, _, f in units]
    return units, had, set().union(*had)


def small(word):
    return word.lower() in SMALL or word.isdigit() and len(word) < 3


def fitting(asked, all_):
    """The pieces with a word of the question, the best first: how good each is, and its best sentence. Then the words that are nowhere, and what is like them.
    A rare word says more than a frequent one, and words that stand side by side as they were asked more than the same ones apart."""
    (units, had, there), near = all_words(all_), {}
    for q in asked:
        parts = {x.lower() for x in re.findall(r"[A-Z]?[a-z]{2,}", q)}
        near[q] = {w: a for w in there if (a := alike(q, w))} or {w: .4 for w in there if w.lower() in parts}      # `MultiMap` isn't there, but `Map` is
    many = {q: sum(not h.isdisjoint(near[q]) for h in had) for q in near}
    rare = {q: log(1 + len(units) / (1 + many[q])) * (.15 if small(q) else 1) for q in near}
    close = {q: {w for w, a in near[q].items() if a > .7} for q in near}
    pairs = [(close[a], close[b], .5 * min(rare[a], rare[b])) for a, b in zip(asked, asked[1:])]
    best = {}
    for (x, i, fields), h in zip(units, had):
        good = 0
        for q, r in rare.items():
            if not h.isdisjoint(near[q]):
                much = sum(k * min(2, sum(near[q].get(w, 0) for w in ws)) for ws, k in fields)
                good += r * (much / (much + 1) + (q == x.head and (len(asked) == 1 or not q.isalpha())))                   # its own line, if somebody asks for a name
        if good:
            good += sum(k for a, b, k in pairs if not h.isdisjoint(a) and not h.isdisjoint(b) and any(v in a and w in b for ws, _ in fields[:-1] for v, w in zip(ws, ws[1:])))
            good *= .5 if x.path.startswith("guide/") and x.path not in for_authors() else 1
            if good > best.get(id(x), (0,))[0]:
                best[id(x)] = good, i, x
    return sorted(best.values(), key=lambda b: -b[0]), {q: get_close_matches(q, there, 3, .8) for q in near if not many[q] and not small(q)}


# What is said.

def around(text, i, most, between):
    """A sentence and those around it."""
    first = last = i
    size = lambda a, b: sum(len(x.split()) for x in text[a:b + 1])
    while True:
        if last + 1 < len(text) and size(first, last + 1) <= most:
            last += 1
        elif first and size(first - 1, last) <= most:
            first -= 1
        else:
            return "… " * bool(first) + between.join(text[first:last + 1]) + " …" * (last + 1 < len(text))


def beside(code, asked):
    """At most seven lines of code: those with a word of the question and what is around them."""
    lines = code.split("\n")
    if len(lines) > 7:
        good = [sum(max((alike(q, w) for w in words(x)), default=0) for q in asked) for x in lines]
        first = max(range(len(lines) - 6), key=lambda i: sum(good[i:i + 7]))
        lines = lines[first:first + 7]
    return "\n".join("    " + re.sub(r"\s{2,}//", "  //", x) for x in lines)


def answer(question):
    asked = list(words(question)[:40])                      # somebody may put in all that the compiler said
    all_ = tuple(x for x in pieces() if "help" in asked or not any("laser.py help" in t for t in x.text))       # how to ask is no answer
    good, unknown = fitting(asked, all_)
    nowhere = [q + f" (but {', '.join(near)})" * bool(near) for q, near in unknown.items()][:8]
    out = [f"Nothing here says {', '.join(nowhere)}."] * bool(nowhere) + ["`help` alone lists the subjects."] * (not good)
    left, had, messages = MOST - len(" ".join(out).split()), set(), 0
    for g, i, x in good:
        if g < .3 * good[0][0] or left < 15:
            break
        said, new = x.under == "messages", (x.text[i] if x.text else "", x.code)
        if new in had or said and messages == 2:            # nothing twice, and not only messages
            continue
        text = around(x.text, i, min(PIECE if had else FIRST, left - 8), " / " if said else " ") if x.text else ""
        one = "\n".join([f"{x.path}:{x.at} ({x.under})", *["  " + text] * bool(text), *[beside(x.code, asked)] * bool(x.code)])
        if (n := len(one.split())) <= left:
            out.append(one)
            had.add(new)
            left, messages = left - n, messages + said
    return "\n".join(out)


def subjects():
    """Ten lines: what the pages are about."""
    named = [(p, re.findall(r"^##? (.+)$", p.read_text(), re.M)) for p in pages()]
    first, rest = named[0], sorted(named[1:], key=lambda x: -len(x[1]))
    out = ["python3 -B laser.py help WORD …   what the guide, the library and the messages say about that, in at most 250 words",
           f"README.md: {', '.join(first[1][1:])}"]
    out += [f"guide/{p.name}: {', '.join(heads[1:])}" for p, heads in sorted(rest[:7])]
    return [*out, f"Also in guide/: {', '.join(p.stem for p, _ in sorted(rest[7:]))}. In the library: {', '.join(p.stem for p in sorted((HERE / 'std').glob('*.lsr')))}"]


def main(args):
    print(answer(" ".join(args)) if args else "\n".join(subjects()))
