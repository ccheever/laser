"""Declarations, types and names: all of a program except what its functions do."""
import copy
import re
from functools import lru_cache
from pathlib import Path

import js_ts
from disk import text_of
from names import BOTH, EIGHT, HOST, NO_CASE, NULL, OVERLAP, TOO_LONG, add_file, all_or_none, along, below, bound, dies, ends_like_a_part, far, free, in_c, inside, line_in, own_in_c, plain
from naming import Declared, nowhere
from rings import back, turning
from syntax import Far, Parser, TwoWays, Wrong, nodes, own_names

BITS = {"u8": 8, "u16": 16, "u32": 32, "u64": 64, "i8": 8, "i16": 16, "i32": 32, "i64": 64}
REALS = {"f32": 32, "f64": 64}
LANES = r"([ui](?:8|16|32|64)|f32|f64)x(\d+)"
CHECKED = {"+": "add", "-": "sub", "*": "mul", "/": "div", "%": "rem", "<<": "shl", ">>": "shr"}
C_WORDS = set("auto break case char const continue default do double else enum extern float for goto if inline int long register restrict return short "
              "signed sizeof static struct switch typedef union unsigned void volatile while bool true false asm typeof errno stdin stdout stderr".split())
MOST, BYTES, SPACE = (1 << 31) - 1, 4_000_000_000, 1 << 47  # so many elements a piece can have, and so many bytes, or so many if an element has a megabyte: `LIMIT_` in rt.h
# What C's library calls its own. Clang and LLVM go by these names (Builtins.td and TargetLibraryInfo.td, 22 and 23). Where C calls one they may take theirs, or another (`pow(2, x)` becomes `exp2(x)`), or count on what
# it does: `access` changes nothing that it is given. And libraries call some themselves: `%` for floats is `fmod`. `needed` in tests/test.py looks at what those need, and that it stands here.
BY_NAME = "C has a function called {0}, and Clang goes by that name: it takes that one, or counts on what it does. So this one needs another name"
TAKEN = {n + x for x in ("", "f", "l") for n in ("acos acosh acospi asin asinh asinpi atan atan2 atan2pi atanh atanpi cabs cacos cacosh carg casin casinh catan catanh cbrt ccos ccosh ceil cexp cimag clog conj copysign cos cosh cospi cpow cproj creal "
         "csin csinh csqrt ctan ctanh erf erfc exp exp10 exp2 expm1 fabs fdim finite floor fma fmax fmaximum fmaximum_num fmin fminimum fminimum_num fmod frexp hypot ilogb ldexp lgamma llrint llround log log10 "
         "log1p log2 logb lrint lround modf nan nearbyint nextafter nexttoward pow powi remainder remquo rint round roundeven scalbln scalbn sin sincos sincospi sinh sinpi sqrt tan tanh tanpi tgamma trunc"
         ).split()} | set("abort abs access aligned_alloc alloca arc4random_buf atexit atof atoi atol atoll bcmp bcopy bzero calloc chmod chown clearerr clock_gettime closedir ctermid dlsym execl execle execlp execv execvP "
                         "execve execvp execvpe exit fclose fdopen feof ferror fflush ffs ffsl ffsll fgetc fgetc_unlocked fgetpos fgets fgets_unlocked fileno fiprintf flockfile fls flsl flsll fopen fopen64 fork fprintf fputc "
                         "fputc_unlocked fputs fputs_unlocked fread fread_unlocked free fscanf fseek fseeko fseeko64 fsetpos fstat fstat64 fstatvfs fstatvfs64 ftell ftello ftello64 ftrylockfile funlockfile fwrite "
                         "fwrite_unlocked getauxval getc getc_unlocked getchar getchar_unlocked getcontext getentropy getenv getitimer getlogin_r getpwnam getrandom gets gettimeofday htonl htons index iprintf isalnum isalpha "
                         "isascii isblank iscntrl isdigit isgraph islower isprint ispunct isspace isupper isxdigit labs lchown llabs longjmp lstat lstat64 madvise malloc memalign memccpy memchr memcmp memcpy memmove mempcpy "
                         "memrchr memset memset_pattern16 memset_pattern4 memset_pattern8 mkdir mktime mmap munmap ntohl ntohs open open64 opendir pclose perror popen posix_memalign pread printf pthread_create putc "
                         "putc_unlocked putchar putchar_unlocked puts pvalloc pwrite qsort read readlink realloc reallocarray reallocf realpath remove rename rewind rindex rmdir savectx scanf sched_yield setbuf setitimer "
                         "setjmp setvbuf siglongjmp sigsetjmp siprintf snprintf sprintf sscanf stat stat64 statvfs statvfs64 stdc_bit_ceil stdc_bit_floor stdc_bit_width stdc_count_ones stdc_count_zeros stdc_first_leading_one "
                         "stdc_first_leading_zero stdc_first_trailing_one stdc_first_trailing_zero stdc_has_single_bit stdc_leading_ones stdc_leading_zeros stdc_memreverse8 stdc_rotate_left stdc_rotate_right stdc_trailing_ones "
                         "stdc_trailing_zeros stpcpy stpncpy strcasecmp strcat strchr strcmp strcoll strcpy strcspn strdup strerror strlcat strlcpy strlen strncasecmp strncat strncmp strncpy strndup strnlen strpbrk strrchr "
                         "strspn strstr strtod strtof strtok strtok_r strtol strtold strtoll strtoul strtoull strxfrm syscall sysconf sysctlbyname system times tmpfile tmpfile64 toascii tolower toupper umask uname ungetc "
                         "unlink unsetenv utime utimes valloc vec_calloc vec_free vec_malloc vec_realloc vfork vfprintf vfscanf vprintf vscanf vsnprintf vsprintf vsscanf wcschr wcscmp wcslen wcsncmp wmemchr wmemcmp wmemcpy "
                         "wmemmove write".split())


def word(t):
    return isinstance(t, str) and t in BITS


def real(t):
    """A number with a fraction. It isn't a word: what words can do, it can't, unless somebody said so."""
    return isinstance(t, str) and t in REALS


def number(t):
    return word(t) or real(t)


def loan(t):
    return isinstance(t, tuple) and t[0] == "loan"


def listed(t):
    """A list that owns its elements and can grow."""
    return isinstance(t, tuple) and t[0] == "list"


def vec(t):
    return isinstance(t, tuple) and t[0] == "vec"


def lanes(t):
    """`u8x16` as a type, if that is what this name says."""
    m = isinstance(t, str) and re.fullmatch(LANES, t)
    if m and (BITS.get(m[1]) or REALS[m[1]]) * int(m[2]) in (64, 128, 256, 512) and int(m[2]) > 1:
        return "vec", m[1], int(m[2])


def within(n, t):
    """Does a word of this type hold this number?"""
    return -(1 << BITS[t] - 1) <= n < 1 << BITS[t] - 1 if t[0] == "i" else 0 <= n < 1 << BITS[t]


def unsaid(n):
    """The type of a number that nothing gives one."""
    return "u32" if within(n, "u32") else "u64" if n >= 0 else "i64"


def taken_type(kind, name):
    """Would this be a second type with the name of one that is there already?"""
    return kind in ("record", "sum", "struct", "anystruct", "enum", "type") and (name in (*BITS, *REALS, "bool") or bool(lanes(name)))


def gap(n):
    """Is this room in a record, declared as `_`, and no field? They are numbered."""
    return n[:1] == "_" and n[1:].isdigit()


def fraction(e):
    """Is this a number with a fraction, or worked out from some?"""
    return e[0] == "real" or e[0] == "un" and e[2] == "-" and fraction(e[3]) or e[0] == "bin" and e[2] in "+-*/" and (fraction(e[3]) or fraction(e[4]))


def holds(big, small):
    """Does every value of one word fit the other?"""
    return big == small or (big, small) == ("f64", "f32") or word(big) and word(small) and BITS[big] > BITS[small] and (big[0] == small[0] or small[0] == "u")


@lru_cache(None)
def cid(name):
    """A part of a record, as C knows it: none of its words ends like this. Some of our macros do, and what is called like one gets one more, and so does what would then be called like that."""
    return name + ("__" if name.rstrip("_") in ends_like_a_part() else "_")


def say(t):
    """A type as its author would write it."""
    if t is None:
        return "nothing"
    if isinstance(t, str):
        return t
    if t[0] == "vec":
        return f"{t[1]}x{t[2]}"
    if t[0] == "or":
        return f"{say(t[1])} or {say(t[2])}"
    return f"{say(t[1])}[{t[2] if t[0] == 'array' else '+' if t[0] == 'list' else ''}]" if t[0] in ("array", "loan", "list") else t[1]


def long_(t):
    """Is this an array whose elements need numbers of 64 bits? All of it is more than a piece can have, see `past`."""
    return isinstance(t, tuple) and t[0] == "array" and t[2] >> 31 > 0


KNOWN = {}                                                  # what `waits` has said, with the body, so that its number stays its own


def waits(body):
    """Does this body have a `wait` in it?"""
    if not isinstance(body, (tuple, list)):
        return False
    known = KNOWN.get(id(body))
    if known is None:
        KNOWN[id(body)] = known = body, body[:1] == ("wait",) or any(x[0] == "wait" for x in nodes(body))
    return known[1]


def promise(d):
    """What a function says with `ships`: where, no check, no call, how many instructions a turn has at most, no memory, no `extern`, and which of these it may call. Or nothing."""
    return d[6][1:] if d[6:] and d[6] != "inline" else None


def meant(d):
    """A declaration without what it promises of its machine code, which means nothing."""
    return d if not promise(generic.plainly(d)) else (*d[:4], meant(d[4])) if d[0] == "anyfn" else d[:6]


def called(e):
    """The names of the functions that this calls itself, or gives to one that may call them: `apply(x, next)`."""
    calls, given = all_called(e)
    return calls | given


def calls_of(d, decls):
    """What a function calls. If it has a word as a name for something of its own, it still calls the function that is called so, but it doesn't give that one to others."""
    (calls, given), takes = all_called(d[5]), own_names(d)
    given -= takes.keys() | calls
    both = {n for n in given if n in decls}
    both = both and both & inside(d[5])
    return {n for n in calls if takes.get(n) != "function"} | (given - (both - free(d[5])) if both else given)


def all_called(e):
    """Both of these, each by itself."""
    out, given, todo = set(), set(), [e] if isinstance(e, (tuple, list)) else []
    for e in todo:                                          # which grows here
        if type(e) is tuple and e:
            if e[0] == "call":
                f = e[2]
                if f[0] == "name":
                    out.add(f[2])
                elif f[0] == "dot":
                    out.add("." + f[3])
                for x in e[3]:
                    x = x[3] if x[0] == "label" else x
                    if x[0] == "name":
                        given.add(x[2])
            elif e[0] == "make" and isinstance(e[2], str):
                out.add(e[2])
                given.update(x[2] for _, x in e[3] if x[0] == "name")
        todo += [x for x in e if type(x) is tuple or type(x) is list]
    return tuple({n for n in names if type(n) is not Far} for names in (out, given))


def bare(x):
    """A tree without its line numbers, to compare two versions."""
    if isinstance(x, (tuple, list)):
        cut = isinstance(x, tuple) and len(x) > 1 and isinstance(x[0], str) and type(x[1]) is int
        return tuple(bare(y) for i, y in enumerate(x) if not (cut and i == 1))
    return x


def named(x):
    """The names in a tree that may be declared somewhere else. The fields of a record and the cases of an enum are not."""
    if isinstance(x, str) or not isinstance(x, (tuple, list)):
        return {x} if isinstance(x, str) else set()
    kind = x[0] if x and isinstance(x, tuple) and isinstance(x[0], str) else ""
    if kind == "dot":
        x = x[2:3]
    elif kind == "call" and x[2][0] == "dot":               # which function that is depends on what stands before the dot
        x = "." + x[2][3], x[2][2], *x[3:]
    elif kind[:3] == "any":
        x = x[4:]
    elif kind == "case":                                    # it may be a number that has a name
        x = x[4:] if type(x[4]) is not Far else ()
    elif kind == "open":
        x = x[2], *x[5:]
    elif kind == "make":
        x = x[2], *(e for _, e in x[3])
    elif kind == "struct":
        x = [t for _, _, t in x[3]] + [e[5] for e in x[4]]
    elif kind == "enum":
        x = [y for _, fields, e in x[3] for y in (e, *(t for _, t in fields))] + [e for _, e in x[4:]]      # the last is what C gets
    elif kind in ("fn", "pub", "law", "extern") and type(x[1]) is int:       # and not the type of a function
        x = *(t for _, _, t in x[3]), *x[4:]
    elif kind:
        x = x[1:]
    return set().union(*map(named, x))


class Program:
    """One or more files that share their names. A name that a file uses and does not declare is for the file that
    puts the program together to supply: a real disk or a model of one, a large table or a small one."""

    laws = {}                                               # those that became functions: see lawful.py

    def __init__(self, path, new=None, read=text_of, moved=()):
        """With `new`, this is the version before it: its functions stand beside those of the new one."""
        self.path, self.new, self.old, self.read, self.also = Path(path), new, None, read, moved
        self.prefix = "old_" if new else "f_"
        self.decls, self.order, self.errors, self.loaded, self.views = {}, [], [], {}, {}      # and what each file means by its words: see naming.py
        self.evens, self.made, self.sizes, self.whole_sizes, self.parts, self.fronts, self.mentions, self.moved, self.marks = {}, {}, {}, {}, {}, {}, {}, {}, False
        self.timed = None                                   # the function that `time` is about
        self.vast, self.rooms = {}, {}                      # what `lent` and `room_of` found out about a type
        self.longs = {}                                     # where long arrays were declared, which may have more than a piece can: see `past`
        self.numbered = {}                                  # what constants are, by name, with the declaration that says so
        self.by_name, self.twins = {}, None                 # `by_dot` has these, and `twins` in generic.py those
        self.open_names, self.elsewhere, self.answered = [], {}, {}      # names that may be over, and what is known of functions that aren't compiled again: see `names_over`
        self.asked, self.skipped, self.fresh = [], [], []   # what is being worked out, and functions that `--old` cannot compare, because they are others now, or weren't there
        self.jumps = False                                  # does a loop that ends in a `match` go straight from arm to arm?
        self.slow = None                                    # why a loop is not done many turns at a time, if that is asked for
        self.files = new.files if new else []
        self.texts = new.texts if new else []
        self.first = new.first if new else []               # the number that this file begins with, see `add_file`
        self.types, self.known, self.helpers, self.blocks = (new.types, new.known, new.helpers, new.blocks) if new else ([], {}, {}, {})
        self.doubt, self.planted = new and new.doubt or set(), new.planted if new else []
        self.externs, self.consts, self.spots, self.names, self.alive = (new.externs, new.consts, new.spots, new.names, new.alive) if new else ({}, {}, [], [], [])
        self.finals = {}                                    # functions for C that end an owner
        self.tidies = {}                                    # functions that put right what a law is given
        self.floats = {}                                    # which types have a float in them
        self.owners = {}                                    # which types have a list in them
        self.straight = {}                                  # see counts.py
        self.eachs = {}                                     # what records say of the elements of their lists
        self.turned = {}                                    # blocks that do some turns of the loop in a function at once
        self.gone = {}                                      # copies that others stand for, because they are the same: see fold.py
        self.asm, self.code = {}, {}                        # the same in instructions, and the words of those that ship
        self.shown = {}                                     # loops that ship with their blocks: the core, and its C
        self.grows = None                                   # does what is left of it have lists, if somebody knows that?
        self.claimed, self.keepers = {}, {}                 # what authors say of who holds what, for each declaration and for each file: see holds.py
        self.unsaid = {}                                    # types of TypeScript that have no counterpart
        self.seen = {}                                      # the types in functions with blocks: see lower.py
        self.apart = False                                  # is this going to be several C files? See units.py
        self.hands, self.given = False, {}                  # does `at once` get its threads? And the types of what its turns are given
        self.one_core = False                               # it is gone from this program: `on_one_core` in once.py
        self.prices = {}                                    # about how many operations a call takes: `price` in once.py
        self.level = ""                                     # what the names of the doors end in, if there are several versions of each: see targets.py
        self.adds, self.kept = False, []                    # do turns add to a list? And trees that have to stay, because their numbers are looked at. See adds.py
        self.deep, self.thrown = 0, []                      # how many functions are being compiled, and loops whose turns may be thrown away: see `lost` in adds.py
        self.raw, self.real, self.devices = {}, False, {}         # instructions that nobody judges, whether they ship, and records that stand for a device: see raw.py
        self.moving, self.let_in, self.regions = set(), set(), []    # what devices change by themselves, the `pub` functions that only run when a `raw` one lets them in, and where devices lie
        self.fast, self.ships = {}, set()                   # other bodies for functions, and those that are proved and go out
        self.tokens, self.stems, self.ends_in, self.copies, self.same_block = {}, {}, {}, {}, {}     # what a copy for other types is made of, and so on: see generic.py
        self.turns_of = {}                                  # the turns of a loop that are a function of their own, and the one that the loop stands in
        self.load(self.path, 0)
        self.settle()
        for d in list(self.fast.values()):
            self.beside(d)

    def load(self, path, at, stem="", given={}):
        if not self.loaded:
            self.plan = generic.names_of(self, path, self.also)
            self.decls = Declared() if self.plan.any_far() else self.decls
        if self.has_loaded(path, at, stem, given):
            return
        unit = self.plan.of(path, stem)
        try:
            text = self.read(path) if unit.text is None else unit.text
        except OSError:
            path, text = js_ts.beside(path, self.read)      # TypeScript may have the records
            if text is None:
                self.errors.append(Wrong(at, f"there is no file {path}, and the library has {', '.join(sorted(x.stem for x in generic.STD.glob('*' + path.suffix)))}"))
                return
        first = add_file(self, generic.file_name(self, path), text)
        if len(self.files) > 256:
            self.errors.append(Wrong(first << 16 | 1, "a program has at most 256 files, and one of more than 65,000 lines counts as several"))
            return
        self.views[first] = unit
        self.errors += [Wrong((first << 16) + line, what) for line, what in unit.wrong]
        if known := [(unit.line(start), w) for w, start in unit.open.items() if w in given]:
            self.errors += [Wrong((first << 16) + line, f"this file is given {w} by the one that uses it, so {w} is known here without `open`") for line, w in known]
            return
        try:
            p = js_ts.parser(path, Parser)(text, first, given, unit)
        except Wrong as e:
            self.errors.append(e)
            return
        for d in p.file():
            if d[0] not in ("block", "asm", "raw", "fast") and not unit.says(d):
                own = d[0] == "use" and next((w for w in re.findall(r"\w+", text.split("\n")[(d[1] & 65535) - 1].partition(" with ")[2]) if w in given), None)
                self.errors.append(Wrong(d[1], f"this file was given {own} itself and can't give that on as it is. Give it a name here, `const MINE: u32 = {own}` or `type Mine = {own}`, and then that" if own else
                                         f"write this so that `{'open' if d[0] == 'opens' else d[0]}` and the name are in one line, with nothing between them"))
            elif d[0] in ("block", "asm", "raw", "fast") and type(d[2]) is Far:
                self.errors.append(Wrong(d[1], d[2].never.why(d[2])))
            elif d[0] == "use":
                self.load(*(self.plan.leads(path, d) or generic.found(self, path, d)))
            elif d[0] == "opens":
                pass
            elif d[0] == "held":
                self.keepers.setdefault(first, []).append(d)
            elif d[0] == "block":
                self.turned.setdefault(d[2], []).append(d)
            elif d[0] == "asm":
                self.asm.setdefault(d[2], []).append(d)
            elif d[0] == "raw":
                if d[2] in self.raw:
                    self.errors.append(Wrong(d[1], f"{d[2]} has its instructions at {self.where(self.raw[d[2]][1])}"))
                self.raw.setdefault(d[2], d)
            elif d[0] == "fast":
                if d[2] in self.fast:
                    self.errors.append(Wrong(d[1], f"{d[2]} has a fast body at {self.where(self.fast[d[2]][1])}"))
                self.fast.setdefault(d[2], d)
            elif taken_type(d[0], d[2]):
                self.errors.append(Wrong(d[1], f"{d[2]} is a type of the language, so this needs another name"))
            elif d[2] in self.decls:
                self.errors.append(Wrong(d[1], f"{d[2]} is already at {self.where(self.decls[d[2]][1])}"))
            else:
                self.decls[d[2]], self.tokens[d[2]] = d, (p.t, *getattr(p, "spans", {}).get(d[2], ()))      # TypeScript has nothing for many types
                self.order.append(d[2])
                if d[2] in self.plan.fronts:
                    self.stems[d[2]] = self.plan.fronts[d[2]]
        self.claimed.update(getattr(p, "claimed", {}))
        self.errors += [e for e in p.errors if not (self.new and type(e) is TwoWays)]
        self.devices.update(getattr(p, "devices", {}))
        self.unsaid[path.name] = getattr(p, "unsaid", {})

    def has_loaded(self, path, at, stem, given):
        """Is this file there already? Then it has to have been given the same."""
        for t in (t for ts in given.values() for t in ts if type(t[1]) is Far):
            self.errors.append(Wrong(t[2], t[1].never.why(t[1])))
        key, given = (self.plan.resolved(path), stem), {n: [t[1] for t in ts] for n, ts in given.items()}
        if self.loaded.setdefault(key, given) is given:
            return False
        if self.loaded[key] != given:
            self.errors.append(Wrong(at, f"{path.stem} is used in two places, and only one of them can say what it is given. `use {path.stem} as` another name makes it two"))
        return True

    def settle(self):
        generic.settle(self)
        if self.raw or self.devices:
            raw.settle(self)

    def aside(self):
        """The same program once more. What is compiled there, and all that it calls, is no part of the one that ships."""
        g = copy.copy(self)
        for name, x in vars(self).items():
            if type(x) in (dict, list, set, Declared):
                setattr(g, name, copy.copy(x))
        g.slow = None
        return g

    def in_text(self, name):
        """Does the text declare this? Else it is a copy, or nothing."""
        return name in self.decls and name not in self.copies

    def many_types(self, name):
        """Is this one text for many types, or some turns of one? Then a line may be there for some of them only."""
        return self.turns_of.get(name, name) in self.copies

    def taken(self, name):
        return name in self.decls

    def add_copy(self, name, d, by):
        """A declaration for some types: see generic.py."""
        new = generic.only_lent(self, generic.unnamed(self, generic.filled(d, by, name, *self.tokens[d[2]])))     # it is read once more
        if self.one_core:
            from once import without
            new = without(new, [])
        self.decls[name] = new
        self.order.append(name)
        generic.side_by_side(self, new[4:], d[4][4:])

    def beside(self, d):
        """A fast body is a function of its own, `NAME_fast`, that takes and gives what the plain one does."""
        _, at, name, body = d
        plain, mine = self.decls.get(name, " "), name + "_fast"
        if plain[0] not in ("fn", "pub") or waits(plain[5]) or waits(body) or mine in self.decls:
            what = f"{mine} is already at {self.where(self.decls[mine][1])}" if mine in self.decls else f"there is no function {name} that this could be the fast body of, and that does not wait" + ". It is for many types" * (plain[0] == "anyfn")
            return self.errors.append(Wrong(at, what))
        self.decls[mine] = "fn", at, mine, plain[3], plain[4], [s for s in plain[5] if s[0] == "needs"] + body
        self.order.append(mine)                             # that it doesn't call the plain one is seen in `all_of`, where it is known what `x.f()` calls

    def at_of(self, name):
        """Where it is declared."""
        return self.decls[name][1]

    def where(self, at):
        return f"{self.files[at >> 16]}:{line_in(self, at)}"

    def mark(self, at):
        """With `show`, C hears for which line of R each of its lines is."""
        return f'#line {line_in(self, at)} "{in_c(self.files[at >> 16])}"\n' if self.marks else ""

    def marked(self, lines):
        if not self.marks:
            return lines
        from show import marked
        return marked(lines)

    def fns(self, *kinds):
        return [self.decls[n] for n in self.order if self.decls[n][0] in kinds]

    def block(self, stmts, at=0):
        """The number of a block, to see which ones a law reaches."""
        mine = self.same_block.get(id(stmts), id(stmts))    # a copy for other types has the blocks of its text
        if mine not in self.blocks:
            self.blocks[mine] = len(self.spots)
            self.alive.append(stmts)                        # or the next list could get its address
            self.spots.append(stmts[0][1] if stmts else at)
        return self.blocks[mine]

    def number_of(self, name):
        if name not in self.names:
            self.names.append(name)
        return self.names.index(name)

    # What a changed version of something would change.
    def reach(self, name, calls):
        """This name and all that its declaration mentions, however far. Without `calls`, functions are left out."""
        out, todo = set(), [name] if name in self.decls else []
        while todo:
            n = todo.pop()
            if n in out:
                continue
            out.add(n)
            if n not in self.mentions:
                self.mentions[n] = generic.meant_in(self, named(self.decls[n]))
            todo += [m for m in self.mentions[n] if calls or self.decls[m][0] in ("type", "struct", "anystruct", "enum", "const")]
        return out

    def comes_back(self, name, fast=False, sure=False):
        """Does this function call itself, however indirectly? With `fast`, also by way of fast bodies. Which f is called by `x.f()` is not known here, so that is any of them, and
        with `sure` none of them."""
        out, todo = set(), [name] + [name + "_fast"] * fast
        while todo:
            more = {m for m in generic.meant_in(self, (n for n in calls_of(generic.plainly(self.decls[todo.pop()]), self.decls) if not sure or n[0] != ".")) if self.decls[m][0] in ("fn", "pub", "anyfn")} - out
            more |= {m + "_fast" for m in more if fast and m in self.fast} - out
            out |= more
            todo += more
        return name in out or self.copies.get(name, " ")[0] in out

    def way_back(self, d):
        """The shortest way over which this function calls itself, for a message."""
        came, todo, name = {}, [d[2]], d[2]
        while todo and name not in came:
            f = todo.pop(0)
            for m in sorted(generic.meant_in(self, (n for n in calls_of(generic.plainly(self.decls[f]), self.decls) if n[0] != ".")), key=lambda m: self.decls[m][1]):
                if self.decls[m][0] in ("fn", "pub", "anyfn") and m not in came:
                    came[m] = f
                    todo.append(m)
        way = [came.get(name, name)]
        while way[-1] != name:
            way.append(came[way[-1]])
        way = way[-2::-1]
        return f"comes back to itself: {', '.join([name, *(f'{m} ({self.where(self.decls[m][1])})' for m in way), name])}" if way else "calls itself"

    def changed(self, name, calls=True):
        key, other = (name, calls), self.old or self.new
        if name in self.copies:
            return any(self.changed(n, calls) for n in {self.copies[name][0]} | named([generic.written(t) for t in self.copies[name][1]]))
        if key not in self.moved:
            a, b = self.reach(name, calls), other.reach(name, calls)
            self.moved[key] = a != b or any(bare(meant(self.decls[n])) != bare(meant(other.decls[n])) for n in a)
        return self.moved[key]

    # Numbers that are known now.
    def const(self, e, here=lambda name: None, want=None):
        """`here` tells what a name means in the function that asks, because its own names come first."""
        return self.number(e, here, want)[0]

    def number(self, e, here, want=None):
        """What this is, and the type that it has because of a constant in it that has one. Then it is worked out in that type as anywhere else: what doesn't fit isn't known, so a run stops there. `+%` and
        the like go round in that type, or in the one that somebody wants."""
        kind = e[0]
        if kind == "num":
            return e[2], None
        if kind == "name":
            d = self.decls.get(e[2], (None,)) if not here(e[2]) else (None,)
            t = self.type(d[3], d[1]) if d[0] == "const" else None
            if d[0] != "const" or t is not None and not word(t):
                return None, None
            if self.numbered.get(e[2], (None,))[0] is not d:      # worked out once: 30 of them, each twice the one before, would take for ever
                self.numbered[e[2]] = d, self.once(d, lambda: self.const(d[4], want=t))
            return self.numbered[e[2]][1], t
        if kind == "dot" and e[3] == "len" and e[2][0] == "name" and not here(e[2][2]) and self.decls.get(e[2][2], " ")[0] == "const":
            d = self.decls[e[2][2]]
            t = self.once(d, lambda: self.type(d[3], d[1]))     # as many as stand there
            return (t[2] if t and t[0] == "array" and t[2] < 1 << 32 else None), None       # a number without a type, as in a function
        if kind == "size":
            t = self.type(e[2], e[1], here)
            if why := self.no_size(t):
                raise Wrong(e[1], why)
            return self.size(t), None
        if kind == "call" and e[2][0] == "name" and e[2][2] == "offset_of" and not here("offset_of") and e[2][2] not in self.decls:
            return self.offset(e, here), None
        if kind == "un" and e[2] in ("-", "~"):
            a, t = self.number(e[3], here, want)
            if e[2] == "~":                                 # all bits of what somebody wants
                t = None if t and want and t != want else t or want
                return (~a & (1 << BITS[t]) - 1 if t[0] == "u" else ~a, t) if a is not None and word(t) and within(a, t) else (None, None)
            return (None, t) if a is None or t and not within(-a, t) else (-a, t)
        if kind == "bin":
            op, shift = e[2].rstrip("%") or "%", e[2] in ("<<", ">>", "<<%")
            a, t = self.number(e[3], here, want)
            b, u = (None, None) if a is None else self.number(e[4], here, "u32" if shift else t or want)      # as in a run, where a number takes the type of what is next to it
            if b is None:
                return None, None
            if e[2] == "<<%" and b >= 64:                   # 0 in every word, as for 40 in a u32, and a run says so
                return None, None
            if op in ("/", "%") and b == 0 or shift and not 0 <= b < 64:
                raise Wrong(e[1], "this has no value")
            if shift and self.says(e[4], here) is None:     # how far that goes has nothing to do with what it is a word of
                u = None
            if t or u:                                      # a number without a type takes that of the other one, if it fits, and a smaller word grows
                t = t or next((w for w in (want if shift else u,) if word(w) and within(a, w)), unsaid(a))
                u = t if shift else u or (t if within(b, t) else unsaid(b))
                t = t if holds(t, u) else u if holds(u, t) else None
                if not t or shift and b >= BITS[t] or op in ("/", "%") and not within(abs(a) // abs(b) * (1 if (a < 0) == (b < 0) else -1), t):
                    return None, None
            n = {"+": lambda: a + b, "-": lambda: a - b, "*": lambda: a * b, "/": lambda: abs(a) // abs(b) * (1 if (a < 0) == (b < 0) else -1),
                 "%": lambda: abs(a) % abs(b) * (1 if a >= 0 else -1), "<<": lambda: a << b, ">>": lambda: a >> b,
                 "&": lambda: a & b, "|": lambda: a | b, "^": lambda: a ^ b}.get(op, lambda: None)()
            if n is not None and op != e[2]:
                if not (w := t or want) or not t and not (within(a, w) and within(b, w)):
                    return None, None
                n = n % (1 << BITS[w])
                n, t = n - (1 << BITS[w]) * (w[0] == "i" and n >> BITS[w] - 1), w      # what comes after that goes on in this type, too
            return (None, None) if n is None or t and not within(n, t) else (n, t)
        return None, None

    def unknown(self, e, here, t):
        """Where a number that ought to be known now isn't, and why."""
        for x in e[3:] if e[0] in ("bin", "un") else ():
            if self.number(x, here, t)[0] is None:
                return self.unknown(x, here, t)
        w, far = (self.number(e[3], here, t)[1] or t, self.number(e[4], here, t)[0] if e[0] == "bin" and e[2] in ("<<", ">>", "<<%") else 0) if e[0] in ("bin", "un") else (t, 0)
        if far >= BITS.get(w, 64):
            return e[1], f"{'an' if w[0] == 'i' else 'a'} {w} has {BITS[w]} bits, so {e[2]} {far} {'always gives 0' if e[2] == '<<%' else 'always stops the program'}"
        if e[2] == "~" and e[0] == "un":
            return e[1], f"`~` works with all bits of a word, and that is a {w} here, not a {t}"
        if e[0] in ("bin", "un"):
            return e[1], f"the result of this `{e[2]}` does not fit {t}" + ". `+%`, `-%` and `*%` go round" * (e[2] in ("+", "-", "*"))
        what = e[2] if e[0] == "name" else "what a function gives" if e[0] == "call" else "this"
        if e[0] == "name" and type(what) is str and what not in self.decls and here(what) is None:
            return e[1], nowhere(self, what)
        return e[1], f"{what} is not known now. Only numbers and other constants are"

    def says(self, e, here):
        """The type that this number has because a constant in it was declared with one: that type for the name of such a constant, "" for something worked out with one, and None if it takes the type of
        what is next to it."""
        if e[0] == "name" and not here(e[2]):
            d = self.decls.get(e[2], (None,))
            return self.type(d[3], d[1]) if d[0] == "const" and d[3] is not None else None
        return "" if any(isinstance(x, tuple) and self.says(x, here) is not None for x in e[3:]) and e[0] in ("un", "bin") else None

    def once(self, d, job):
        """Work out a declaration, unless that takes the same declaration again."""
        if d[2] in self.asked:
            raise Wrong(d[1], f"{d[2]} needs {d[2]} first")
        self.asked.append(d[2])
        try:
            return job()
        finally:
            self.asked.pop()

    # Types. A C name for each, declared before it is used.
    def type(self, t, at=0, here=lambda name: None):
        if t is None or number(t) or t in ("bool", "Luck"):
            return t if type(t) is not Far else t.refuse()
        if got := generic.record_type(self, t, at, here):
            return got
        if isinstance(t, tuple):
            if t[0] == "fn":
                raise Wrong(at, "a function is filled in where another one is called, so it can't be kept or stand in a table. Write a `match` over a number that says which one")
            if t[0] == "or":
                gives, fault = self.type(t[1], at, here), self.type(t[2], at, here)
                if loan(gives):
                    raise Wrong(at, "a loan cannot be given back")
                raw.no_device(self, gives, at, "given back")
                if not self.flat(fault):
                    raise Wrong(at, "what comes after `or` has to be an enum of plain names")
                self.lent(gives, at, True)
                return "or", gives, fault
            if t[0] == "array" and not isinstance(t[2], int):
                n = self.const(t[2], here)
                if not n or not 0 < n < 1 << 40:
                    raise Wrong(at, "an array needs a length that is known now, from 1 to 0xffffffffff")
                t = "array", t[1], n
                if n >> 11:                                 # it may be `past` what a piece can have, once it is known how large its elements are
                    self.longs[t] = at
            return (t[0], self.part(self.type(t[1], at, here), at, "an element", t[0] != "list"), *t[2:]) if t[0] in ("array", "loan", "list") else t
        d = self.decls.get(t)
        if (not d or d[0] not in ("struct", "enum", "type")) and lanes(t):
            return lanes(t)
        if not d and t == "text":                           # bytes in UTF-8, which JavaScript hands over as a string
            return "list", "u8"
        if d and d[0] == "type":
            return self.once(d, lambda: self.type(d[3], d[1]))
        if d and (d[0] in ("struct", "enum") or d[0] in ("fn", "pub") and waits(d[5])):
            return "enum" if d[0] == "enum" else "struct", d[2]
        raise Wrong(at, f"there is no type {t}{js_ts.why(self, t)}")

    def unlike(self, d, parts):
        """These parts of a declaration, if each has a name of its own. The name comes first."""
        for i, (n, *_) in enumerate(parts):
            if n in [m for m, *_ in parts[:i]]:
                raise Wrong(d[1], f"{d[2]} has two things that are called {n}")
        return parts

    def part(self, t, at, what, row=False):
        """Part of a record, a sum or an array can be all but a loan, which would outlive what it was lent from, and an `or`. Devices can only stand in a `row`."""
        if not row:
            raw.no_device(self, t, at, f"{what.split(' of ')[0]} of something else")
        if t is None or loan(t) or vec(t) or t[0] == "or":
            raise Wrong(at, f"{what} is only lent, so nothing can keep it" if loan(t) else f"{what} cannot be {say(t)}: keep its words, and make the vector where it is used" if vec(t) else f"{what} has to be a value")
        return t

    def takes(self, t):
        """How many bytes this takes, where an address has 8. For WebAssembly, something with a list in it takes fewer."""
        from js_types import layout
        if t not in self.whole_sizes:
            self.whole_sizes[t] = self.size(t) or layout(self, t)[0]
        return self.whole_sizes[t]

    def most(self, t):
        """So many of these a piece can have, as `LIMIT_` in rt.h says."""
        n = max(self.takes(t), 1)
        return max(min((SPACE if n >> 20 else BYTES) // n, MOST), 1)

    def past(self, t):
        """Is this an array with more in it than a piece can have? Then only one element is for use, or a piece of it. Whoever wants all of it asks `piecemeal`."""
        return isinstance(t, tuple) and t[0] == "array" and t[2] > self.most(t[1])

    def far_apart(self, t):
        """May two elements of this be 4 GB apart, or nearly? See HALVES in rt.h."""
        return self.takes(t) >> 31 > 0 if t[0] == "array" else self.takes(t[1]) >> 20 > 0

    def piecemeal(self, t, at=None):
        """All of this array is wanted at once."""
        if self.past(t):
            raise Wrong(at or self.longs.get(t, 0), f"{say(t)} has more than {self.much(t)}, so it can't be lent, copied, compared, shown or made up as a whole. Name one element, or a piece")

    def much(self, t):
        return "0x7fffffff elements" if long_(t) else "4,000,000,000 bytes"

    def lent(self, t, at, value=False):
        """What holds a long array is only lent. As a `value` nothing has 4 GB either: Clang counts what `{0}` leaves out in 32 bits, and no stack has room for it."""
        if not isinstance(t, tuple):
            return
        if t not in self.vast:
            def long(t, around=()):
                if not isinstance(t, tuple) or t in around:
                    return False
                if t[0] == "array":
                    return self.past(t) and self.much(t) or long(t[1], around)
                parts = [x for _, x in self.fields(t)] if t[0] == "struct" and self.decls[t[1]][0] == "struct" else [x for _, fs in self.cases(t) for _, x in fs] if t[0] == "enum" else t[1:2] if t[0] == "or" else ()
                return next(filter(None, (long(x, (*around, t)) for x in parts)), "")
            room = self.room(t[1] if t[0] == "or" and t[1] else t) >> 30      # first, as it finds out what is in there, and so if there are long arrays
            self.vast[t] = long(t) if self.longs else "", room
        self.piecemeal(t, at)
        holds, much = self.vast[t]
        if holds or value and much > 3:
            raise Wrong(at, f"{say(t)} {f'holds an array with more than {holds}' if holds else f'has {much} GB'}, so it can only be lent, and never be made up, copied or given back. `clear(edit x)` makes all of it zeros")

    def by_dot(self, t):
        """The fields of a record that have a name. It is asked at each dot."""
        fields = self.fields(t)
        was, by = self.by_name.get(t[1], (None, None))
        if was is not fields:
            self.by_name[t[1]] = fields, (by := {n: (n, x) for n, x in fields if not gap(n)})
        return by

    def fields(self, t):
        d = self.decls[t[1]]
        if d[0] != "struct":
            return self.function(d)["record"]
        if t[1] not in self.parts:
            if odd := [n for n, _, _ in d[3] if gap(n)]:
                raise Wrong(d[1], f"{odd[0]} is how the compiler calls room that has no name, so this field needs another one")
            self.parts[t[1]] = self.unlike(d, [(f"_{i}" if n == "_" else n, self.part(self.type(x, at), at, n)) for i, (n, at, x) in enumerate(d[3])])
        return self.parts[t[1]]

    def story(self, t):
        """The places where a function that waits can be, if this is the record of one: a name and a number for each."""
        if isinstance(t, tuple) and t[0] == "struct" and self.decls[t[1]][0] != "struct":
            return self.function(self.decls[t[1]])["places"]

    def cases(self, t):
        d = self.decls[t[1]]
        return self.unlike(d, [(n, self.unlike(d, [(f, self.part(self.type(x, d[1]), d[1], f)) for f, x in fs])) for n, fs, _ in d[3]])

    def numbers(self, t):
        """The number that stands for each case of an enum of plain names."""
        out = []
        for _, _, e in self.decls[t[1]][3]:
            out.append(self.const(e, want="u32") if e else out[-1] + 1 if out else 0)
            if out[-1] is None or not 0 <= out[-1] < 1 << 32:
                raise Wrong(self.decls[t[1]][1], f"each case of {t[1]} needs a number that is known now, and one that fits a u32")
        return out

    def flat(self, t):
        return isinstance(t, tuple) and t[0] == "enum" and not any(fs for _, fs, _ in self.decls[t[1]][3])

    def tag(self, t):
        """The word that says which case it is, for a sum without parts: the smallest that has room."""
        return next(w for w in ("u8", "u16", "u32") if len(self.decls[t[1]][3]) <= 1 << BITS[w])

    def small(self, t):
        """Is this handed over as it is? Everything else is handed over by its place."""
        return number(t) or t == "bool" or loan(t) or vec(t) or self.flat(t)

    def lies(self, mode, t):
        """Does C hand this over by its place?"""
        return loan(t) or mode != "read" or not self.small(t)

    def owns(self, t):
        """Is there a list in this? Then it has one owner, and is not copied without being asked."""
        if not isinstance(t, tuple) or t[0] in ("loan", "vec", "pointer") or t[0] == "struct" and self.decls[t[1]][0] != "struct" or self.flat(t):
            return False                                    # what a function that waits keeps has no lists
        if t not in self.owners:
            with all_or_none(self.owners):
                self.owners[t] = False                      # one that contains itself is told by `c`
                self.owners[t] = self.has_owner(t)
        return self.owners[t]

    def has_owner(self, t):
        parts = [t[1]] if t[0] in ("array", "or") else [x for _, x in self.fields(t)] if t[0] == "struct" else [x for _, fs in self.cases(t) for _, x in fs] if t[0] == "enum" else []
        return listed(t) or any(map(self.owns, parts))

    def device(self, t):
        """Which device this stands for, or several of one kind side by side. Nothing else can have one in it. A program can only lend it on: see raw.py."""
        while isinstance(t, tuple) and t[0] in ("array", "loan", "list"):
            t = t[1]
        return isinstance(t, tuple) and t[0] == "struct" and t[1] in self.devices and t[1]

    def believes(self, b):
        """Is this said about what we believe, and not by what ships?"""
        return b.sure and not b.looks or b.d[2] in self.raw or b.d[2] in getattr(self, "laws", ()) or self.only_said(b.d)

    def evenly(self, t):
        """A variable begins where C may read any word in it, as C may be lent it: see `begins_at` in share.py. What a type says of itself isn't enough, because words in a record may lie anywhere."""
        return " __attribute__((aligned(16)))" if isinstance(t, tuple) and self.size(t) else ""

    def only_ships(self):
        """Is this C for what ships with instructions in it, or for a device? It has nothing of what we believe of those, so a fact is only looked at for mistakes, and nothing stays of what it would need."""
        return self.real and bool(self.raw or self.devices)

    def only_said(self, d):
        """What takes a device without `edit` and `shared` looks at what we believe. Nothing that ships can call it."""
        return any(mode == "read" and self.device(t) for mode, _, t in self.params(d))

    def room(self, t, around=()):
        """About how many bytes this takes, lists without what is in them."""
        if t in around:                                     # it contains itself, which `c` tells
            return 0
        if t[0] == "array":
            return t[2] * self.room(t[1], around)
        if t[0] == "struct":
            return sum(self.room(x, (*around, t)) for _, x in self.fields(t))
        if t[0] == "or":
            return 8 + (self.room(t[1], around) if t[1] else 0)
        if t[0] == "enum":
            return 8 + max((sum(self.room(x, (*around, t)) for _, x in fs) for _, fs in self.cases(t)), default=0)
        return self.size(t) or 8

    def room_of(self, t):
        if t not in self.rooms:
            self.rooms[t] = self.room(t)
        return self.rooms[t]

    def huge(self, t, most=1 << 26):
        """Is this so large that no stack has room for it? Then a law gets it in memory of its own, all zeros but for a few places."""
        return isinstance(t, tuple) and t[0] in ("array", "struct") and not self.owns(t) and self.room(t) > most

    def size(self, t):
        """How many bytes something has that is nothing but words, or None. They lie side by side, in order, wherever
        they are, so a file can rely on it."""
        if number(t):
            return (BITS.get(t) or REALS[t]) // 8
        if vec(t):
            return (BITS.get(t[1]) or REALS[t[1]]) * t[2] // 8
        if not isinstance(t, tuple) or t[0] in ("loan", "list", "enum", "or", "pointer"):
            return None
        if t[0] == "array":
            got = self.size(t[1])
            return got and got * t[2]
        if t[1] not in self.sizes:
            with all_or_none(self.sizes):
                self.sizes[t[1]] = None                         # one that contains itself has none, and `c` says so
                parts = [self.size(x) for _, x in self.fields(t)] if self.decls[t[1]][0] == "struct" and t[1] not in self.devices else [None]
                self.sizes[t[1]] = None if None in parts else sum(parts)
        return self.sizes[t[1]]

    def no_size(self, t):
        """Why nobody can rely on the size of this, with the part of a record that it lies at. Nothing if it has one."""
        if self.size(t):
            return ""
        has, x, seen = "", t, []                            # a record may contain itself, and that is told elsewhere
        while isinstance(x, tuple) and (x[0] == "array" or x[0] == "struct" and self.decls[x[1]][0] == "struct") and x not in seen:
            if x[1] in self.devices:
                return f"{x[1]} stands for a device, and what stands in it is only what we believe, so it has no size that a program could ask for"
            seen.append(x)
            n, x = ("", x[1]) if x[0] == "array" else next((n, x) for n, x in self.fields(x) if not self.size(x))
            has += f".{n}" * bool(n)
        kind = {"enum": "sum", "list": "list", "loan": "loan"}.get(x[0], say(x)) if isinstance(x, tuple) else x
        what = f"{say(t)} has {has[1:]}, which is a {kind}, and a {kind}" if has else say(x) if kind == say(x) else f"{say(x)} is a {kind}, and a {kind}"
        return f"{what} has no size that a file could rely on. Only numbers have one, and records and arrays of them"

    def offset(self, e, here):
        """`offset_of(Plan.items)`: how many bytes lie in front of this part of a record."""
        x, way, at = e[3][0] if len(e[3]) == 1 else ("",), [], 0
        while x[0] == "dot":
            x, way = x[2], [x[3], *way]
        if not way or x[0] != "name" or here(x[2]) or not x[2][:1].isupper():
            raise Wrong(e[1], "`offset_of(…)` takes a record and one of its fields, like `offset_of(Plan.items)`")
        t = self.type(x[2], e[1], here)
        for n in way:
            if not (isinstance(t, tuple) and t[0] == "struct" and self.decls[t[1]][0] == "struct"):
                raise Wrong(e[1], f"`offset_of(…)` is where a field lies in a record, and {say(t)} is none")
            before = []
            for m, x in self.fields(t):
                if m == n:
                    break
                before.append(self.size(x))
            else:
                raise Wrong(e[1], f"{say(t)} has no {n}. It has {', '.join(m for m, _ in self.fields(t) if m[0] != '_')}")
            if None in before or not self.size(t):
                raise Wrong(e[1], f"{say(t)} has no size that a file could rely on, so its fields have no offsets")
            at, t = at + sum(before), x
        return at

    def even(self, t):
        """For something that is nothing but words: at a multiple of what it begins in C, Rust and everywhere else. If its words don't lie where others would put them, it is 1."""
        if not isinstance(t, tuple) or vec(t):
            return self.size(t)
        if t[0] == "array":
            return self.even(t[1])
        if t[1] not in self.evens:
            at, most, fit = 0, 1, True
            for _, x in self.fields(t):
                w = self.even(x)
                fit, at, most = fit and at % w == 0, at + self.size(x), max(most, w)
            self.evens[t[1]] = most if fit and at % most == 0 else 1
        return self.evens[t[1]]

    def reals(self, t):
        """Is there a float in here? Then the same bytes and the same value are two things: 0 is -0, and NaN isn't NaN."""
        if not isinstance(t, tuple) or self.flat(t):
            return real(t)
        if t not in self.floats:
            with all_or_none(self.floats):
                self.floats[t] = False
                parts = [t[1]] if t[0] in ("array", "or", "loan", "list", "vec") else [x for _, x in self.fields(t)] if t[0] == "struct" else [x for _, fs in self.cases(t) for _, x in fs] if t[0] == "enum" else []
                self.floats[t] = any(map(self.reals, parts))
        return self.floats[t]

    def at(self, t):
        """The C type for a place that need not be where C wants words to be."""
        return t + "_" if number(t) else self.c(t)

    def c(self, t):
        if t is None:
            return "void"
        if isinstance(t, str):
            return t
        name = {"vec": lambda: f"V{t[2]}_{t[1]}", "array": lambda: f"A{t[2]}_{self.c(t[1])}", "loan": lambda: f"S_{self.c(t[1])}", "list": lambda: f"G_{self.c(t[1])}", "or": lambda: f"O{len(self.c(t[1]))}_{self.c(t[1])}_{self.c(t[2])}"}.get(
            t[0], lambda: f"{'Told_' if self.new and self.changed(t[1]) else 'T_'}{t[1]}")()
        if self.story(t) and name in self.known:            # the record of a function that waits is known once the function is
            return name
        if name not in self.known:
            self.known[name] = None
            try:
                text = self.typedef(t, name)
            except Wrong:
                del self.known[name]                        # or whoever asks next hears that it contains itself
                raise
            self.known[name] = t
            self.types.append(text)
        elif self.known[name] is None:
            raise Wrong(self.decls[t[1]][1] if t[0] in ("struct", "enum") else 0, f"{say(t)} would contain itself")
        return name

    def wide(self, t):
        """Are these lanes, or may there be some? In memory they are in the record of a function that waits, and lie at a multiple of 8 there, as `malloc` gives no more than 16, and a program in C that holds one only 8."""
        return vec(t) or isinstance(t, tuple) and t[0] == "or" and vec(t[1])

    def side_by_side(self, t):
        """Has this `or` a word for why, and a word for what there is?"""
        return bool(t[1]) and (word(t[1]) or self.flat(t[1]) or 0 < (self.size(t[1]) or 0) <= 8)

    def typedef(self, t, name):
        if t[0] in ("array", "struct", "enum") and (room := self.room(t)) >> 46:
            raise Wrong(self.longs.get(t, 0) if t[0] == "array" else self.decls[t[1]][1], f"{say(t)} would have {room >> 40} TB, and no address leads that far")
        tight = " __attribute__((packed, may_alias))" if self.size(t) else ""
        # Where C may leave gaps, all lies where it would in Rust too, although C thinks that words of ours can lie anywhere.
        even = lambda x: " __attribute__((packed, aligned(8)))" if self.wide(x) else f" __attribute__((aligned({self.even(x)})))" if not tight and self.size(x) and not number(x) else ""
        rows = lambda fs: " ".join(f"{self.c(x)} {cid(n)}{even(x)};" for n, x in fs)
        if vec(t):
            text = f"typedef {t[1]} {name} __attribute__((vector_size({self.size(t)})));"
        elif t[0] == "array":
            text = f"typedef struct {{ {self.c(t[1])} a[{t[2]}]; }}{tight} {name};"
        elif t[0] == "loan":
            text = f"typedef struct {{ {self.at(t[1])} *p; u32 len; }} {name};"
        elif t[0] == "list":
            text = f"typedef struct {{ {self.at(t[1])} *p; u32 len, room; }} {name};"
        elif t[0] == "or":
            apart = " __attribute__((aligned(8)))" if self.side_by_side(t) else ""
            text = f"typedef struct {{ {'u64' if apart else 'u32'} why; {self.c(t[1]) + f' x{apart}; ' if t[1] else ''}}} {name};"  # each in a register of its own, so nobody takes them apart
        elif t[0] == "struct" and self.real and t[1] in self.devices:          # what we believe of it stays here: see raw.py
            text = f"typedef struct {{ const u8 regs[{(self.devices[t[1]][0] or (0, 1))[1]}]; }} {name};"
        elif t[0] == "struct":
            text = f"typedef struct {{ {rows(self.fields(t))} }}{tight} {name};"
        elif self.flat(t):
            text = f"typedef {self.tag(t)} {name};"
        else:
            parts = " ".join(f"struct {{ {rows(fs)} }} {cid(case)};" for case, fs in self.cases(t) if fs)
            text = f"typedef struct {{ u32 tag; union {{ {parts} }} u; }} {name};"
        return text

    def helper(self, what, t):
        """A small C function for one type: eq, show, draw, or the number of a case. Returns its name."""
        with all_or_none(self.helpers):
            return self.helper_for(what, t)

    def helper_for(self, what, t):
        from each import settled
        what = "eq" if what == "alike" and not self.reals(t) else what      # `alike` is `==`, but NaN is like NaN and 0 isn't like -0
        name, c = f"{what}_{self.c(t)}", self.c(t)
        if isinstance(t, str) or name in self.helpers:
            return name
        if what != "fill":
            self.piecemeal(t)
        self.helpers[name] = ""
        sub = lambda x: self.helper(what, x)
        if vec(t) and what in ("eq", "alike", "show", "draw"):          # in the record of a function that waits
            one = f"{sub(t[1])}"
            text = {"show": f"static void {name}(const {c} *a) {{ printf(\"[\"); for (u32 i = 0; i < {t[2]}; i++) {{ {t[1]} x = (*a)[i]; if (i) printf(\", \"); {one}(&x); }} printf(\"]\"); }}",
                    "draw": f"static {c} {name}(void) {{ {c} x; for (u32 i = 0; i < {t[2]}; i++) x[i] = {one}(); return x; }}"}.get(what) or (
                    f"static bool {name}(const {c} *a, const {c} *b) {{ for (u32 i = 0; i < {t[2]}; i++) {{ {t[1]} x = (*a)[i], y = (*b)[i]; if (!{one}(&x, &y)) return 0; }} return 1; }}")
        elif what in ("eq", "alike"):
            if t[0] == "array":
                L = [f"for (u32 i = 0; i < {t[2]}; i++) {{ JUMP; if (!{sub(t[1])}(&a->a[i], &b->a[i])) return 0; }}"]
            elif loan(t) or listed(t):
                L = [f"if (a->len != b->len) return 0; for (u32 i = 0; i < a->len; i++) {{ JUMP; if (!{sub(t[1])}(&a->p[i], &b->p[i])) return 0; }}"]
            elif t[0] == "struct":
                L = [f"if (!{sub(x)}(&a->{cid(n)}, &b->{cid(n)})) return 0;" for n, x in self.fields(t)]
            elif t[0] == "or":
                L = ["if (PART_(a->why) != PART_(b->why)) return 0;"] + ([f"if (!a->why && !{sub(t[1])}(&a->x, &b->x)) return 0;"] if t[1] else [])
            elif self.flat(t):
                L = ["if (PART_(*a) != PART_(*b)) return 0;"]
            else:
                L = ["if (PART_(a->tag) != PART_(b->tag)) return 0;"] + [f"if (a->tag == {i} && !{sub(x)}(&a->u.{cid(k)}.{cid(n)}, &b->u.{cid(k)}.{cid(n)})) return 0;"
                                                          for i, (k, fs) in enumerate(self.cases(t)) for n, x in fs]
            if self.reals(t):
                pass
            elif self.size(t):
                L = [keys.equal_words(self, t) or f"return !memcmp(a, b, {self.size(t) if self.size(t) < 1 << 29 else f'LENGTH_({self.size(t)}ull)'});"]
            elif (loan(t) or listed(t)) and self.size(t[1]):
                L = [f"return a->len == b->len && (!a->len || alike_(a->p, b->p, a->len * (u64){self.size(t[1])}));"]
            text = f"static bool {name}(const {c} *a, const {c} *b) {{ {' '.join(L)} return 1; }}"
        elif what == "show":
            if t[0] in ("array", "loan", "list"):
                n, p = (t[2], "a->a") if t[0] == "array" else ("a->len", "a->p")
                each = f"printf(\"[\"); for (u32 i = 0; i < {n}; i++) {{ if (i) printf(\", \"); if (i >= 40) {{ printf(\"...\"); break; }} {sub(t[1])}(&{p}[i]); }} printf(\"]\");"
                L = [f"if (!show_text({p}, {n})) {{ {each} }}" if t[1] == "u8" else each]
            elif t[0] == "struct":
                L = [f"printf(\"{generic.said(t[1])}(\");"] + [f"printf(\"{', ' if i else ''}{n}: \"); {sub(x)}(&a->{cid(n)});" for i, (n, x) in enumerate(self.fields(t))] + ["printf(\")\");"]
            elif t[0] == "or":
                L = [f"if (a->why) {{ {self.c(t[2])} w = ({self.c(t[2])})((u32)a->why - 1); {sub(t[2])}(&w); }} else {{ printf(\"Fine\"); " +
                     (f"printf(\"(\"); {sub(t[1])}(&a->x); printf(\")\"); " if t[1] else "") + "}"]
            else:
                tag = "*a" if self.flat(t) else "a->tag"
                L = [f"if ({tag} == {i}) {{ printf(\"{generic.said(t[1])}.{k}{'(' if fs else ''}\"); " + " printf(\", \"); ".join(f"{sub(x)}(&a->u.{cid(k)}.{cid(n)});" for n, x in fs) +
                     (" printf(\")\");" if fs else "") + " }" for i, (k, fs) in enumerate(self.cases(t))]
            text = f"static void {name}(const {c} *a) {{ {' '.join(L)} }}"
        elif what == "fill" and t[0] == "array":            # zeros that nobody touches take no memory. The numbers of the others are often small, or somebody has them already
            i = f"u32 i = pick_any(2) ? pick_any({t[2]}) : pick_any({min(t[2], 64)});"
            if long_(t):
                i = f"u64 i = pick_any(2) ? (u64)pick_any({(t[2] - 1 >> 20) + 1}) << 20 | pick_any(1 << 20) : pick_any(64); if (i >= {t[2]}ull) i = {t[2] - 1}ull;"
            one = f"{sub(t[1])}(&a->a[i], in);" if self.huge(t[1]) else f"a->a[i] = {self.helper('draw', t[1])}(); if (showing) printf(\"    %s[%{'llu' if long_(t) else 'u'}] = \", in, i), {self.helper('show', t[1])}(&a->a[i]), printf(\"\\n\");"
            text = f"#ifdef PROVE\n{c} nondet_{c}(void);\n#endif\nstatic void {name}({c} *a, const char *in) {{\n#ifdef PROVE\n*a = nondet_{c}();\n#else\nfor (u32 k = pick_any(9); k--;) {{ {i} {one} }}\n#endif\n}}"
        elif what == "fill":
            L = [f"{sub(f)}(&x.{cid(n)}, FIELD_{i});" if self.huge(f) else f"x.{cid(n)} = {self.helper('draw', f)}(); if (showing) printf(\"    %s = \", FIELD_{i}), {self.helper('show', f)}(&x.{cid(n)}), printf(\"\\n\");"
                 for i, (n, f) in enumerate(self.fields(t))] + settled(self, t) + generic.tidied(self, t)
            inner = re.sub(r"(?<![.>])\bx\b", "(*a)", " ".join(L))     # without the names of the fields, because one may be `x`
            inner = re.sub(r"\bFIELD_(\d+)\b", lambda m: f'"{self.fields(t)[int(m[1])][0]}"', inner)
            text = (f"static void {self.tidies[t]}({self.at(t)} *);\n" if t in self.tidies else "") + f"static void {name}({c} *a, const char *in) {{ {inner} }}"
        elif what in ("drop", "copy"):
            text = self.owned(what, t, name, c, sub)
        elif what == "draw":
            if listed(t):                                   # fewer of those that have lists again
                L = [f"u32 n = pick_len({8 if self.owns(t[1]) else 64}); if (n) FULL(&x, n); for (; x.len < n; x.len++) x.p[x.len] = {sub(t[1])}();"]
            elif t[0] == "array" and t[2] > 4096:             # too many to choose each one: all alike, but for a few
                L = [f"{self.c(t[1])} all = {sub(t[1])}(); for (u32 i = 0; i < {t[2]}; i++) x.a[i] = all; for (u32 k = pick_any(9); k--;) {{ u32 i = pick_any({t[2]}); x.a[i] = {sub(t[1])}(); }}"]
            elif t[0] == "array":
                L = [f"for (u32 i = 0; i < {t[2]}; i++) x.a[i] = {sub(t[1])}();"]
            elif t[0] == "struct":
                L = [f"x.{cid(n)} = pick_any({len(self.story(t))});" if n == "at" and self.story(t) else f"x.{cid(n)} = {sub(f)}();" for n, f in self.fields(t)] + settled(self, t) + generic.tidied(self, t)
            elif self.flat(t):
                L = [f"x = ({c})pick_any({len(self.cases(t))});"]
            else:
                L = [f"x.tag = pick_any({len(self.cases(t))});"] + [f"if (x.tag == {i}) x.u.{cid(k)}.{cid(n)} = {sub(f)}();" for i, (k, fs) in enumerate(self.cases(t)) for n, f in fs]
            text = (f"static void {self.tidies[t]}({self.at(t)} *);\n" if t in self.tidies else "") + f"static {c} {name}(void) {{ {c} x = {{0}}; {' '.join(L)} return x; }}"
            if t[0] == "array" and word(t[1]) and t[2] > 16:    # the prover takes a long one as a whole
                text = f"#ifdef PROVE\n{c} nondet_{c}(void); static {c} {name}(void) {{ return nondet_{c}(); }}\n#else\n{text}\n#endif"
        elif what == "case":
            got = self.numbers(t)
            if len(set(got)) < len(got):
                raise Wrong(self.decls[t[1]][1], f"two cases of {t[1]} have the same number, so C can't say which one it means")
            text = f"static inline u32 {name}(u32 a) {{ switch (a) {{ {' '.join(f'case {n}u: return {i};' for i, n in enumerate(got))} }} return ~0u; }}"
        else:
            got = self.numbers(t)
            text = f"static inline u32 {name}({c} a) {{ " + ("return a; }" if got == list(range(len(got))) else f"static const u32 n[] = {{{', '.join(map(str, got))}}}; return a < {len(got)} ? n[a] : 0; }}")
        self.helpers[name] = f"#if !defined SHIP || defined TIME\n{text}\n#endif" if what == "draw" else text       # after those that it calls
        self.helpers[name] = self.helpers.pop(name)
        return name

    def owned(self, what, t, name, c, sub):
        """drop: give back what this owns, and leave zeros. copy: the same with memory of its own."""
        if what == "drop":
            each = lambda x, place: f"{sub(x)}(&{place});" if self.owns(x) else ""
            if listed(t):
                L = [f"for (u32 i = a->len; i--;) {{ JUMP; {each(t[1], 'a->p[i]')} }}"] * self.owns(t[1]) + ["if (a->room) free_(a->p, a->room * (u64)sizeof *a->p); a->p = 0; a->len = a->room = 0;"]
            elif t[0] == "array":
                L = [f"for (u32 i = 0; i < {t[2]}; i++) {{ JUMP; {each(t[1], 'a->a[i]')} }}"]
            elif t[0] == "struct":
                L = [each(x, f"a->{cid(n)}") for n, x in self.fields(t)]
            elif t[0] == "or":
                L = [f"if (!a->why) {{ {each(t[1], 'a->x')} }} *a = ({c}){{0}};"]
            else:
                L = [f"if (a->tag == {i}) {{ {' '.join(each(x, f'a->u.{cid(k)}.{cid(n)}') for n, x in fs)} }}" for i, (k, fs) in enumerate(self.cases(t))] + [f"*a = ({c}){{0}};"]
            return f"static inline void {name}({c} *a) {{ {' '.join(L)} }}"
        each = lambda x, to, place: f"{to} = {sub(x)}({'' if loan(x) else '&'}{place}, at);" if self.owns(x) else ""
        if listed(t) or loan(t):
            g, a = self.c(("list", t[1])), "a" if loan(t) else "(*a)"
            fill = f"for (; x.len < {a}.len; x.len++) {{ JUMP; {each(t[1], 'x.p[x.len]', a + '.p[x.len]')} }}" if self.owns(t[1]) else f"memcpy(x.p, {a}.p, {a}.len * (u64)sizeof *x.p); x.len = {a}.len;"
            return f"static {g} {name}({f'{c} a' if loan(t) else f'const {c} *a'}, int at) {{ {g} x = {{0}}; if ({a}.len) {{ if (FULL(&x, {a}.len)) stops(at); {fill} }} return x; }}"
        if t[0] == "array":
            L = [f"for (u32 i = 0; i < {t[2]}; i++) {{ JUMP; {each(t[1], 'x.a[i]', 'a->a[i]')} }}"]
        elif t[0] == "struct":
            L = [each(x, f"x.{cid(n)}", f"a->{cid(n)}") for n, x in self.fields(t)]
        elif t[0] == "or":
            L = [f"if (!a->why) {{ {each(t[1], 'x.x', 'a->x')} }}"]
        else:
            L = [f"if (a->tag == {i}) {{ {' '.join(each(x, f'x.u.{cid(k)}.{cid(n)}', f'a->u.{cid(k)}.{cid(n)}') for n, x in fs)} }}" for i, (k, fs) in enumerate(self.cases(t))]
        return f"static {c} {name}(const {c} *a, int at) {{ {c} x = *a; {' '.join(L)} return x; }}"

    def lists(self):
        """Does anything here grow?"""
        return any(k.startswith("G_") for k in self.known) if self.grows is None else self.grows

    def table(self, d):
        """A const with a type is a table, there once. Returns its type and its C name."""
        name = ("OLD_" if self.new else "K_") + d[2]
        t = self.type(d[3] or (d[4][2] if d[4][0] == "make" else "f64" if fraction(d[4]) else None), d[1])
        if t is None:
            raise Wrong(d[1], f"{d[2]} is no number, so say what type it has" + f". `const {d[2]}: u32[] = …` counts the elements by itself" * (d[4][0] == "list"))
        if name not in self.consts:
            self.lent(t, d[1], True)
            even = f" __attribute__((aligned({self.even(t)})))" if isinstance(t, tuple) and self.size(t) and self.even(t) > 1 else ""      # its type begins anywhere
            self.consts[name] = f"static const {self.c(t)} {name}{even} = {self.body(('fn', d[1], d[2], [], None, [])).still(d[4], t)};"
        return t, name

    def declared(self, d):
        """Find what is wrong with a type or a constant, even if nobody uses it."""
        if d[0] == "type":
            self.type(d[3], d[1])
        elif d[0] != "const":
            self.c(t := self.type(d[2], d[1]))
            from each import facts_of, test_of
            for j, _ in enumerate(facts_of(self, t)):
                test_of(self, t, j)
        elif d[3] or self.const(d[4]) is None:
            self.table(d)

    def parsed(self):
        return self.decls.items()

    # Functions.
    def waits(self, d):
        return waits(d[5])

    def params(self, d):
        if d[2] in self.given:
            return self.given[d[2]]
        lent = lambda mode, t: ("loan", "u8") if t == "text" and mode == "read" and type(t) is not Far and "text" not in self.decls else self.type(t, d[1])      # who only reads takes any bytes
        out = [(mode, n, t) for n, mode, t in self.unlike(d, [(f"_{i}" if n == "_" else n, mode, lent(mode, t)) for i, (mode, n, t) in enumerate(d[3])])]
        for mode, _, t in out:
            if mode == "shared" and not self.device(t):
                from share import fit_to_share
                fit_to_share(self, t, d[1])
            elif mode == "shared" and self.owns(t):
                raise Wrong(d[1], f"{say(t)} has a list in it, and while it is shared, somebody else would have that list. Say what we believe with an array")
        return out

    def handed(self, d):
        """What C hands to a `pub` function. A device is always there, so nobody hands it over."""
        return [x for x in self.params(d) if d[0] != "pub" or not self.device(x[2])]

    def signature(self, d):
        out = [f"{self.c(('struct', d[2]))} *me"] if self.waits(d) else []
        for mode, n, t in self.params(d):
            if loan(t) and d[0] == "extern":                # C has no loans: a pointer, and how many
                out += [f"{'const ' if mode == 'read' else ''}{self.at(t[1])} *p_{n}", f"u32 n_{n}"]
                continue
            place = mode != "read" and not loan(t) or not self.small(t)
            out.append(f"{'const ' if place and mode == 'read' else ''}{self.at(t) if place else self.hand(d, t)} {'*' if place else ''}p_{n}")
        return ", ".join(out) or "void"

    def hand(self, d, t):
        """How a value goes from hand to hand. A case with a number of its own goes to C and Rust as that number, in 32 bits."""
        return "u32" if d[0] in ("extern", "door") and self.flat(t) and self.numbers(t) != list(range(len(self.cases(t)))) else self.c(t)

    def cname(self, d):
        return d[2] if d[0] == "extern" else self.prefix + d[2]

    def function(self, d):
        """What is known of a function, after compiling it if nobody has asked before."""
        name = self.cname(d)
        if d[0] == "extern" and name not in self.externs and own_in_c().fullmatch(name):
            raise Wrong(d[1], f"what S makes has a {name} of its own, so this one needs another name. A function in C can have one and call it")
        if name not in self.made:
            try:
                gives = self.type(d[4], d[1]) if d[4] else None
                self.params(d)
            except Wrong as e:
                self.errors.append(e)
                self.made[name] = {"gives": None, "record": [], "places": {}, "calls": set(), "text": "", "wrong": True}
                return self.made[name]
            self.made[name] = got = {"gives": gives, "record": [], "places": {}, "calls": set(), "text": "", "at": d[1]}
            self.deep += 1
            try:
                if loan(gives):
                    raise Wrong(d[1], "a loan cannot be given back")
                raw.no_device(self, gives, d[1], "given back")
                if d[0] == "extern" and isinstance(gives, tuple) and gives[0] == "or":
                    how = f"Declare it with `-> {say(gives[1])}`" if gives[1] else "Declare it without that"
                    raise Wrong(d[1], f"C and Rust give back words, and no `{say(gives)}`. {how}, and ask in a function around it whether it failed: `if …: return {say(gives[2])}.{self.cases(gives[2])[0][0]}`")
                if d[6:] == ("inline",) and self.waits(d):
                    raise Wrong(d[1], f"{d[2]} waits, so it cannot become part of whoever calls it")
                if d[6:] == ("inline",) and self.comes_back(d[2], sure=True):
                    raise Wrong(d[1], f"{d[2]} cannot become part of whoever calls it, because it {self.way_back(d)}")
                promised_ = promise(d)                            # see promised.py
                how = "" if not d[6:] else "INLINE " if not promised_ else f"ALONE({promised_[0] - d[1]}, {', '.join(str(int(x)) for x in promised_[1:4])}) " if any(promised_[1:4]) else "APART " if not any(promised_[1:]) else ""
                if promised_ and any(promised_[4:]):                    # see leads.py
                    how += f"LEADS({promised_[0] - d[1]}, {int(promised_[4])}, {int(promised_[5])}{', ' * bool(promised_[6])}{promised_[6]}) "
                got["head"] = f"{how}{self.hand(d, gives)} {name}({self.signature(d) if not self.waits(d) else '%s'})"
                if d[0] == "extern":
                    self.externs[name] = f"extern {got['head']};"
                    return got
                b = self.body(d)
                got["text"] = "".join(f"    SIZED(p_{n});\n" for _, n, t in self.params(d) if loan(t) and not self.waits(d)) + b.whole()
                got["record"], got["places"], got["calls"] = b.record, b.places, b.calls
                got["moves"], got["open_names"] = b.may_have_moved(), b.open_names
                if d[2] in self.fast:                       # it may be the one that runs
                    got["moves"].update({(n, (), (name + "_fast", n)): d[1] for _, n, _ in self.params(d)})
                if self.real and d[2] in self.raw:          # the plain body is what we believe, and this is what runs
                    self.externs[name], got["text"], got["calls"] = raw.symbol(self, d, got["head"]), "", set()
                    return got
                if d[2] in self.ships:                      # the plain body is what it says, and the fast one is what runs
                    fast = self.function(self.decls[d[2] + "_fast"])
                    got["text"] = f"    {'return ' if gives else ''}{self.cname(self.decls[d[2] + '_fast'])}({', '.join('p_' + n for _, n, _ in self.params(d))});"
                    got["calls"] = set() if fast.get("wrong") else {self.cname(self.decls[d[2] + "_fast"])}
                if self.waits(d):
                    got["head"] %= self.signature(d)
            except Wrong as e:                              # told once, and not again by everyone who calls it
                self.errors.append(e)
                got["wrong"] = True
            finally:
                self.deep -= 1
            if self.thrown and not self.deep:
                from adds import lost
                lost(self)
        return self.made[name]

    def names_over(self):
        """All is compiled, so it is known what each function may move, and so whether a name that lives across a call is over: see `shaken` in lists.py. What nobody knows counts as all."""
        asks = [x for hangs in {id(h): h for h in [*self.open_names, *(x.get("open_names", ()) for x in [*self.made.values(), *self.elsewhere.values()])]}.values() for x in hangs if id(x) not in self.answered]
        if self.deep or not asks:
            return
        self.answered.update((id(x), x) for x in asks)
        ways, on, todo = {}, [], [by for by, *_ in asks]    # for a function and its parameter, the ways and where that is done
        while todo:
            f, p = x = todo.pop()
            if x not in ways:
                got = self.made.get(f) or self.elsewhere.get(f, {})
                ways[x] = {way: at for (n, way, by), at in got["moves"].items() if n == p and not by} if "moves" in got else {(): 0}
                more = [(x, way, by) for n, way, by in got.get("moves", ()) if n == p and by]
                on += more
                todo += [by for _, _, by in more]
        grown = True
        while grown:
            grown = False
            for x, way, by in on:
                new = {k: at for w, at in ways[by].items() if (k := far((*way, *w))) not in ways[x]}
                grown |= bool(new)
                ways[x].update(new)
        for by, way, places, what, at in asks:
            there = [there for w, there in ways[by].items() if any(any(map(dies, below((*way, *w), x))) and along((*way, *w), x) for x in places)]
            if there:
                self.errors.append(Wrong(at, what.format(f", because of {self.where(min(there))}" if min(there) else "")))

    def all_copies(self):
        return self.copies

    def alone(self):
        """The functions of the file itself that promise something, so somebody has to look at them although nobody calls them. What other files bring along is looked at if it ships."""
        return [d for d in self.promising() if self.first[d[1] >> 16] == 0 and d[2] not in self.copies]

    def looked(self):
        """Those of them whose machine code somebody looks at."""
        return [d for d in self.promising() if any(promise(generic.plainly(d))[1:4])]

    def promising(self):
        return [d for d in self.fns("fn", "pub", "anyfn") if any((promise(generic.plainly(d)) or [0])[1:])]

    def body(self, d):
        from body import Body
        return Body(self, d)

    def reached(self, roots):
        """What is known of these functions and of all that they call. None of it goes out with a name in it that may be over."""
        errors = len(self.errors)
        self.names_over()
        if self.errors[errors:]:
            raise self.errors[errors]
        out, todo = {}, list(roots)
        while todo:
            n = todo.pop()
            if n not in out and n in self.made and "head" in self.made[n] and n not in self.externs and not self.made[n].get("wrong"):
                out[n] = self.made[n]
                todo += sorted(self.made[n]["calls"], reverse=True)      # the same program always gives the same C
        return out

    def written(self, roots):
        """The same, and none of it is still waiting to be compiled: see kept.py."""
        return self.reached(roots)

    def bodies(self, roots, ships=False):
        """Their C."""
        out = self.reached(roots)
        ways = back({n: x["calls"] for n, x in out.items()}) if ships else {}
        return [f"static {x['head']};" for x in out.values()] + [f"{self.mark(x['at'])}static {x['head']} {{\n{turning(x['text'], ways.get(n))}\n}}" for n, x in out.items()]

    def ending(self, t, d):
        """What C calls when it is done with something that has a list. It begins as zeros."""
        if t[0] not in ("struct", "list", "enum") or listed(t) and not isinstance(t[1], str) and t[1][0] not in ("struct", "enum"):
            raise Wrong(d[1], f"C has no name for {say(t)}, so put it into a record")
        name = f"end_{t[1] if t[0] != 'list' else 'list_' + say(t[1])}"
        if name in self.decls:
            raise Wrong(self.decls[name][1], f"C ends a {say(t)} with {name}, so this needs another name")
        self.finals[name] = f"void {name}{self.level}({self.c(t)} *p) {{ if (p) {self.helper('drop', t)}(p); }}"
        return name

    def with_reals(self, t):
        """Is there a number with a fraction in it?"""
        if not isinstance(t, tuple) or self.flat(t):
            return real(t)
        return any(map(self.with_reals, [t[1]] if t[0] in ("array", "loan", "list", "or", "vec") else [x for _, x in self.fields(t)] if t[0] == "struct" else [x for _, fs in self.cases(t) for _, x in fs]))

    def lists_in(self, t, c, so=""):
        """The lists that lie in something, and C that says when they are there: `so` stands in front of how large they are."""
        if not self.owns(t):
            return []
        if listed(t):
            return [(so, c)]
        if t[0] == "struct":
            return [x for f, ft in self.fields(t) for x in self.lists_in(ft, f"{c}.{cid(f)}", so)]
        if t[0] == "array":                                 # a few by themselves, and many in a loop: see `apart`
            of = "k%d_%d_%s" % (c.count("["), t[2], re.match(r"[(*]*(\w+)", c)[1])
            return [x for k in (range(t[2]) if t[2] <= 16 else [of]) for x in self.lists_in(t[1], f"{c}.a[{k}]", so)]
        if t[0] == "or":
            return self.lists_in(t[1], f"{c}.x", f"{so}!{c}.why * ") if t[1] else []
        return [x for i, (k, fs) in enumerate(self.cases(t)) for f, ft in fs for x in self.lists_in(ft, f"{c}.u.{cid(k)}.{cid(f)}", f"{so}({c}.tag == {i}) * ")]

    def door(self, d):
        """A `pub` function as C sees it: loans are a pointer and a length. What C hands over is looked at first."""
        name = lambda d: self.plan.outer.get(d[2], d[2])
        if (n := name(d)) == "main" or n in C_WORDS:
            raise Wrong(d[1], f"C has a {n} of its own, so this one cannot be `pub`")
        if n == "stops":
            raise Wrong(d[1], "what S makes has a function called stops, which others look for. So this one needs another name to be `pub`")
        if n in TAKEN or re.match("_|pthread_|os_unfair_|atomic_|objc_", n):
            raise Wrong(d[1], f"{BY_NAME.format(n)} to be `pub`")
        outer, inner, checks, areas = [], [], [], []
        code = lambda k: f"{'AT$' * self.apart}{d[1] | k << 24}"
        at, no_case, too_long, lent = code(HOST), code(NO_CASE), code(TOO_LONG), [n for _, n, t in self.handed(d) if self.lies(_, t)][:8]
        null = lambda n: code(EIGHT + lent.index(n) if n in lent else NULL)
        for _, n, t in self.params(d):
            if vec(t):
                raise Wrong(d[1], f"C and Rust are given words and pieces of memory, and no vectors. Write `{n}: {t[1]}[{t[2]}]`")
        for mode, name, t in self.params(d):
            if of := self.device(t):                        # nobody hands it over, as it is always there
                inner.append(f"({self.at(t)} *){(self.devices[of][0] or (1, 1))[0]}ull")
                continue
            fixed, n, size = "const " if mode == "read" else "", f"p_{name}", f"n_{name}"       # as C has words and names of its own
            if loan(t):
                c = self.at(t[1])
                outer += [f"{fixed}{c} *{n}", f"size_t {size}"]      # or C would cut a longer one down to 32 bits, and nobody would hear of it
                inner.append(f"({self.c(t)}){{({c} *){n}, (u32){size}}}")
                checks.append(f"if ({size} > {self.most(t[1])}u || __builtin_expect(!{n}, 0) && {size}) stops({size} > {self.most(t[1])}u ? {too_long} : {null(name)});")
                areas.append((mode, n, f"{size} * (u64)sizeof *{n}"))
                # The lists of its elements too. Two of these against each other would take the time of all pairs, so there whoever calls has to know.
                areas += [(mode, f"{x}.p", f"{so}{x}.len * (u64)sizeof *{x}.p") for so, x in self.lists_in(t[1], f"{n}[each_{name}]")]
            elif self.small(t) and mode == "read":
                outer.append(f"{self.hand(('door',), t)} {n}")
                inner.append(n)
                if self.flat(t) and self.numbers(t) != list(range(len(self.cases(t)))):       # C says the number of a case, and here it is which one
                    checks.append(f"{size} = {self.helper('case', t)}({n}); if ({size} >= {len(self.cases(t))}) stops({no_case});".replace(size, f"u32 {size}", 1))
                    inner[-1] = f"({self.c(t)}){size}"
                elif self.flat(t):
                    checks.append(f"if ({n} >= {len(self.cases(t))}) stops({no_case});")
            else:
                outer.append(f"{fixed}{self.at(t)} *{n}")
                inner.append(n)
                checks.append(f"if (!{n}) stops({null(name)});")
                if self.flat(t):                            # in memory it is which case it is, here as in S
                    checks.append(f"if (*{n} >= {len(self.cases(t))}) stops({no_case});")
                elif isinstance(t, tuple) and t[0] == "enum":
                    checks.append(f"if ({n}->tag >= {len(self.cases(t))}) stops({no_case});")
                areas.append((mode, n, f"sizeof *{n}"))
                # Its lists too, as far as they lie in the record itself. For lists in lists, whoever calls has to know.
                areas += [(mode, f"{x}.p", f"{so}{x}.len * (u64)sizeof *{x}.p") for so, x in self.lists_in(t, f"(*{n})")]
        from share import even_words
        checks += [even_words(self, t, f"p_{n}", loan(t) and f"n_{n}", at) for mode, n, t in self.handed(d) if mode == "shared"]
        whose = lambda x: re.match(r"[(*]*(\w+)", x)[1]      # what one of them owns is apart from the rest of it
        def apart(n, a, m, b):
            j, i = sorted(lent.index(x) if x in lent else 8 for x in (whose(n)[2:], whose(m)[2:]))
            c = f"apart({n}, {a}, {m}, {b}, {code(BOTH + i * (i - 1) // 2 + j if i < 8 else OVERLAP)});"
            for k in dict.fromkeys(re.findall(r"\[(k\d+_\d+_\w+)\]", c)):
                c = f"for (u32 {k} = 0; {k} < {k.split('_')[1]}; {k}++) {{ JUMP; {c} }}"
            for x in dict.fromkeys(re.findall(r"\[each_(\w+)\]", c)):
                c = f"for (size_t each_{x} = 0; each_{x} < n_{x}; each_{x}++) {{ JUMP; {c} }}"
            return c
        checks += [apart(n, a, m, b) for i, (x, n, a) in enumerate(areas) for y, m, b in areas[:i] if (x == "edit" or x != y) and whose(n) != whose(m) and not ("[each_" in n and "[each_" in m)]
        for mode, _, t in self.handed(d):
            while isinstance(t, tuple) and t[0] in ("loan", "array"):       # C ends each of them
                t = t[1]
            if mode == "edit" and self.owns(t):
                self.ending(t, d)
        gives, fails = self.to_c(d)
        if gives and not self.small(gives):
            raise Wrong(d[1], f"C and Rust are given only words, so lend it a place for the rest: `edit to: {say(gives)}`")
        # In this file the door has a name that nothing in C's headers has, like `index`. Others know it by its own, and where it can it has that here too: see `plain`.
        own = not self.level and plain(d[2])
        head = f"{self.hand(('door',), gives)} {f'DOOR({d[2]})' if own else f'door_{d[2]}{self.level}'}({', '.join(outer) or 'void'})"
        own = "" if self.level else f'{head} {"CALLED" if own else "NAMED"}("{d[2]}"); '
        call, number_ = f"{self.cname(d)}({', '.join(inner)})", f"({self.hand(('door',), gives)}){self.helper('number', gives)}" if self.flat(gives) else ""
        if fails:
            return f"{self.mark(d[1])}{own}{head} {{ {' '.join(checks)} {self.c(self.function(d)['gives'])} got_ = {call}; return {fails.replace('$', number_)}; }}"
        return f"{self.mark(d[1])}{own}{head} {{ {' '.join(checks)} {'return ' if gives else ''}{number_}({call}); }}"

    def has_door(self, d):
        """Can C call it? One that fails with a sum that says nothing for C is for JavaScript, which gets an error of its own."""
        gives = self.function(d)["gives"]
        return not (isinstance(gives, tuple) and gives[0] == "or" and gives[1]) or len(self.decls[gives[2][1]]) > 4

    def to_c(self, d):
        """What C gets from a door, and how if the door can fail: the value that its sum has for C, `sum Thrown for C u64(1): Thrown`, or for one that gives nothing whether all went well."""
        gives = self.function(d)["gives"]
        if not (isinstance(gives, tuple) and gives[0] == "or"):
            return gives, None
        if gives[1] is None:
            return "bool", "!got_.why"
        name, what = say(gives[2]), say(gives[1])
        if len(self.decls[gives[2][1]]) < 5:
            instead = f"Say at the sum what they get instead, `sum {name} for C {what}(1): …`, or lend" if word(gives[1]) else "Lend"
            raise Wrong(d[1], f"C and Rust get one {what} from this and no `or {name}`. {instead} it a place for the rest: `edit to: {what}`")
        (t, e), at = self.decls[gives[2][1]][4], self.decls[gives[2][1]][1]
        t = self.type(t, at)
        if not word(t) or (n := self.const(e, want=t)) is None:
            raise Wrong(at, f"what C gets for {name} is a number of one type, as in `sum {name} for C u64(1): …`")
        if not -(t[0] == "i") << BITS[t] - 1 <= n < 1 << BITS[t] - (t[0] == "i"):
            raise Wrong(at, f"{n} does not fit {t}")
        if t != gives[1]:
            raise Wrong(d[1], f"C gets {say(t)}({n}) if something fails with {name}, and this gives {what}")
        return gives[1], f"got_.why ? ({self.c(t)}){int(n)}{'ll' if n < 0 else 'ull'} : $(got_.x)"


import keys
import raw
import generic                                              # at the end, because it needs what stands above
