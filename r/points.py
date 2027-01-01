"""What an array holds, for a proof: a number that stands for all of it, or its elements at a few places. LLP 0068.005.

First each content is a number (VER). The same number and the same place give the same element, and nothing else is known. That is quick, and enough for most.
If a check stays open, and elements matter, the same C is asked about once more with CONTENT. Then a content is its elements at a few places P, and all else in it
is unknown. The places are anything at all, chosen before the function begins: ANY1 and ANY2 stand for any two elements, and each spot in the function that reads an
element has a place of its own, for which is said there that it is the one that is read now. Nothing is lost by that, because whatever is read, it could have been
chosen. So a change of one element changes the element at a place if that is the place, and there is nothing to compare."""
from names import all_or_none
from program import number, real

MOST = 40                                                   # places for one type. Whoever reads beyond them knows nothing about what is there

OPS = {
    "any": "static {n} any_{n}(void)",
    "from": "static {n} from_{n}(VER v)",
    "of": "static {n} of_{n}(const {c} *a, u32 len)",
    "id": "static VER id_{n}({n} v)",
    "at": "static {c} at_{n}({n} v, u32 i)",
    "put": "static {n} put_{n}({n} v, u32 i, {c} e)",
    "set": "static {n} set_{n}({n} v, u32 here, {c} e)",
    "but": "static {n} but_{n}({n} v, u64 lo, u64 n)",
    "fill": "static {n} fill_{n}({n} v, u64 lo, u64 n, {c} e)",
    "with": "static {n} with_{n}({n} v, u64 lo, u64 n, {n} src, u64 at)",
    "frame": "static {n} frame_{n}({n} now, {n} was, u64 lo, u64 n)",
    "like": "static bool like_{n}({n} a, {n} b)",
    "equal": "static bool equal_{n}({n} a, {n} b, u32 off, u32 end)",
    "still": "static bool still_{n}({n} a, {n} b)",
    "even": "static void even_{n}({n} *v)",
    "tidy": "static void tidy_{n}({n} *v)",
    "fore": "static u32 fore_{n}({n} v, u32 j, {c} what, u32 i)",
    "what": "static bool what_{n}(u32 j, {c} v)",
}
NUMBERS = {                                                 # what they are while a content is a number
    "any": "{n} v = ({n})nondet_u64(); return v;",
    "from": "return v;",
    "of": "return any_{n}();",
    "id": "return v;",
    "at": "return get_{c}(v, i);",
    "put": "{n} r = any_{n}(); {c} now = get_{c}(r, i); __CPROVER_assume({same}(&now, &e)); return r;",
    "set": "return v;",
    "but": "return any_{n}();",
    "fill": "return any_{n}();",
    "with": "return any_{n}();",
    "frame": "return now;",
    "like": "return a == b;",
    "equal": "return a == b || nondet_bool();",
    "still": "return 0;",
    "even": "",
    "tidy": "",
    "fore": "return __CPROVER_uninterpreted_fore_{n}(v, (u64)what, i);",
    "what": "return 1;",
}
EACH = "for (u32 k = 0; k < POINTS_{n}; k++) "
# How many of a value stand before each place, for counts.py. For the value 0 it is how many are missing, so that a content of zeros is all zeros here as well, however it came to be.
FORE1 = "\n#ifdef VALUES_{n}\nfor (u32 j = 0; j < VALUES_{n}; j++) {{ @ }}\n#endif\n"
LATER = "for (u32 k = OWN_{n}; k < POINTS_{n}; k++) " # nobody counts up to ANY1 or ANY2, so begin where the spots have theirs
FORE = FORE1.replace("@", LATER + "{{ @ }}")
FOLD = lambda x: "\n#ifdef FOLDS_{n}\n" + x + "\n#endif\n"     # what the loop of a function has at each place: see folds.py
IN = "P_{n}[k] >= lo && P_{n}[k] < lo + n"
PLACES = {                                                  # and while it is its elements at some places
    "any": "{n} v = nondet_{n}(); even_{n}(&v); return v;",
    "from": "{n} r; r.id = v; " + EACH + "r.at[k] = get_{c}(v, P_{n}[k]); " + FORE.replace("@", "r.pre[j][k] = v ? nondet_u32() : 0;") + FOLD("if (!v) folds_{n}(&r);") + "if (v) tidy_{n}(&r); return r;",
    "of": "{n} v = any_{n}(); " + EACH + "if (P_{n}[k] < len) __CPROVER_assume({same}(&v.at[k], &a[P_{n}[k]])); return v;",
    "id": "return v.id;",
    "at": EACH + "if (i == P_{n}[k]) return v.at[k]; return {any}();",
    "put": "v.id = (VER)nondet_u64(); " + FOLD("one_{n}(&v, i, &e);") + FORE1.replace("@", "bool was = nondet_bool(); " + EACH + "if (i == P_{n}[k]) was = v.at[k] == VAL_{n}[j]; " + LATER +
                                                           "if (P_{n}[k] > i) v.pre[j][k] += (e == VAL_{n}[j]) - was;") + EACH + "if (i == P_{n}[k]) v.at[k] = e; return v;",
    "set": "v.id = (VER)nondet_u64(); " + FOLD("one_{n}(&v, P_{n}[here], &e);") + FORE.replace("@", "if (LESS_{n}[here][k]) v.pre[j][k] += (e == VAL_{n}[j]) - (v.at[here] == VAL_{n}[j]);") + EACH + "if (SAME_{n}[here][k]) v.at[k] = e; return v;",
    "but": "{n} r = nondet_{n}(); " + EACH + "if (!(" + IN + ")) r.at[k] = v.at[k]; " + FORE.replace("@", "if (P_{n}[k] <= lo) r.pre[j][k] = v.pre[j][k];") + FOLD("kept_{n}(&r, &v, lo, n);") + "even_{n}(&r); return r;",
    "fill": "v.id = (VER)nondet_u64(); " + FOLD("{n} all = nondet_{n}(); kept_{n}(&all, &v, lo, n); like_folds_{n}(&v, &all);") + EACH + "if (" + IN + ") v.at[k] = e; " + FORE1.replace("@", "u32 b = nondet_u32(), one = (e == VAL_{n}[j]) - !VAL_{n}[j]; " + LATER + "if (P_{n}[k] == lo) b = v.pre[j][k]; " + LATER +
                                                          "if (P_{n}[k] >= lo) v.pre[j][k] = P_{n}[k] <= lo + n ? b + one * (P_{n}[k] - (u32)lo) : nondet_u32();") + "tidy_{n}(&v); return v;",
    "with": "{n} r = nondet_{n}(); " + EACH + "if (" + IN + ") {{ {c} e = at_{n}(src, (u32)(at + (P_{n}[k] - lo))); __CPROVER_assume({same}(&r.at[k], &e)); }} else r.at[k] = v.at[k]; " + FORE.replace("@", "if (P_{n}[k] <= lo) r.pre[j][k] = v.pre[j][k];") + FOLD("kept_{n}(&r, &v, lo, n);") + "even_{n}(&r); return r;",
    "frame": EACH + "if (!(" + IN + ")) now.at[k] = was.at[k]; " + FORE.replace("@", "if (P_{n}[k] <= lo) now.pre[j][k] = was.pre[j][k];") + FOLD("kept_{n}(&now, &was, lo, n);") + "tidy_{n}(&now); return now;",
    "like": "if (a.id != b.id) return 0; " + EACH + "if (!{same}(&a.at[k], &b.at[k])) return 0; " + FORE.replace("@", "if (a.pre[j][k] != b.pre[j][k]) return 0;") + FOLD("if (!same_folds_{n}(&a, &b, ~0u)) return 0;") + "return 1;",
    # `==` from `off` to `end`: whoever hears yes knows it of all places in there, and of what a loop has made of them so far. A no says that there is a place, and not which.
    # Two with one number are the same, so there it can't be a no.
    "equal": "bool one = a.id == b.id; if (!one && nondet_bool()) return 0; " + EACH + "if (P_{n}[k] >= off && P_{n}[k] < end && !{eq}(&a.at[k], &b.at[k])) {{ __CPROVER_assume(!one); return 0; }} if (off) return 1; " +
             FORE.replace("@", "if (P_{n}[k] <= end && a.pre[j][k] != b.pre[j][k]) {{ __CPROVER_assume(!one); return 0; }}") + FOLD("if (!same_folds_{n}(&a, &b, end)) {{ __CPROVER_assume(!one); return 0; }}") + "return 1;",
    "still": "return {same}(&a.at[0], &b.at[0]);",
    "even": EACH + "{{ {fair} for (u32 m = 0; m < k; m++) if (SAME_{n}[m][k]) __CPROVER_assume({same}(&v->at[m], &v->at[k])); }} tidy_{n}(v);",
    # These numbers never go down from one place to a later one, and never go up by more than there is between them.
    "tidy": FORE1.replace("@", "u32 s[POINTS_{n}]; " + LATER + """{{ s[k] = v->pre[j][k] + (VAL_{n}[j] ? 0 : P_{n}[k]); __CPROVER_assume(s[k] <= P_{n}[k]); for (u32 m = OWN_{n}; m < k; m++) {{
    if (SAME_{n}[m][k]) __CPROVER_assume(s[m] == s[k]);
    else {{ u32 a = LESS_{n}[m][k] ? m : k, b = a == m ? k : m, up = s[b] - s[a], one = v->at[a] == VAL_{n}[j];
        __CPROVER_assume(s[a] <= s[b] && one <= up && up - one < P_{n}[b] - P_{n}[a]); }} }} }}""") + FOLD("folds_{n}(v);"),
    "fore": FORE1.replace("for (u32 j = 0; j < VALUES_{n}; j++)", "").replace("@", "for (u32 k = OWN_{n}; k < POINTS_{n}; k++) if (i == P_{n}[k]) return v.pre[j][k];") + "return nondet_u32();",
    "what": FORE1.replace("for (u32 j = 0; j < VALUES_{n}; j++)", "").replace("@", "static bool said[VALUES_{n}]; if (!said[j]) {{ said[j] = 1; __CPROVER_assume(VAL_{n}[j] == v); }} return VAL_{n}[j] == v;") + "return 0;",
}
LEADS = {"even": ["tidy"], "of": ["any"], "any": ["even"], "from": ["tidy"], "but": ["any"], "fill": ["any"], "with": ["any", "at"], "put": ["any", "set"], "frame": ["tidy"]}


class Points:
    """A part of Model."""

    def content(self, t):
        """The C type for what an array of these holds."""
        c = self.c(t)
        name = "C_" + c
        if name not in self.contents:
            self.contents[name] = t
            self.types.append(f"#ifdef POINTS_{name}\ntypedef struct {{ VER id; {c} at[POINTS_{name}];\n#ifdef VALUES_{name}\nu32 pre[VALUES_{name}][POINTS_{name}];\n#endif\n#ifdef FOLDS_{name}\nFOLDS_{name}\n#endif\n}} {name};\n#ifdef VALUES_{name}\nstatic {c} VAL_{name}[VALUES_{name}]; {c} nondet_val_{name}(void);\n"
                              f"static void values_{name}(void) {{ for (u32 j = 0; j < VALUES_{name}; j++) VAL_{name}[j] = nondet_val_{name}(); }}\n#endif\n#else\ntypedef VER {name};\n#endif")
        return name

    def on(self, op, t):
        """The C function that does this with the content of an array of these."""
        n, c = self.content(t), self.c(t)
        name = f"{op}_{n}"
        if name not in self.helpers:
            with all_or_none(self.helpers):
                self.helpers[name] = ""
                for x in LEADS.get(op, []):
                    self.on(x, t)
                given = {"n": n, "c": c, "same": self.same(t), "any": self.helper("any", t), "fair": self.fair(t, "v->at[k]")}
                if op == "equal":
                    given["eq"] = self.helper("eq", t) if isinstance(t, tuple) else self.same(t)
                self.helper("get", t)
                text = f"#ifdef POINTS_{n}\n{f'{n} nondet_{n}(void); ' if op in ('any', 'but', 'with') else ''}{OPS[op].format(**given)} {{ {PLACES[op].format(**given)} }}\n#else\n{f'u32 __CPROVER_uninterpreted_fore_{n}({n} v, u64 what, u32 i); ' if op == 'fore' else ''}{OPS[op].format(**given)} {{ {NUMBERS[op].format(**given)} }}\n#endif"
                self.helpers[name] = text                       # after those that it calls
                self.helpers[name] = self.helpers.pop(name)
        return name

    def same(self, t):
        """The C function that says if two elements are the same, bit by bit."""
        if isinstance(t, tuple):
            return self.helper("same", t)
        name = f"same_{t}"
        bits = f"bits_{t}" if real(t) else ""
        self.helpers[name] = f"static bool {name}(const {t} *a, const {t} *b) {{ return {bits}(*a) == {bits}(*b); }}"
        return name


NOTHING = "static void choose(void) {}\n#define HUSH\n#define HEARD\n#define AT_ANY2(...)\n#define SEEN(...)\n#define AGAIN(...)\n#define TAKEN(...)\n#define SPOT(s, at, v, i) at(v, i)\n#define PUT(s, put, set, v, i, ...) put(v, i, (__VA_ARGS__))\n#define ELEMENT(k, at, v, i) at(v, i)\n#define FORE(s, fore, v, j, what, i) fore(v, j, what, i)\n#define ITEMS(n, x, ...) x = x && nondet_bool();\n#define LANES(...)\n#define ZEROS(n, j, many) 0\n#define FOLD(...)\n"


class At(str):
    """The number of an element, and which spot it is that asks for it."""
    spot = None


def places(sites, spots, known, kinds, values, counts, folds=(), pairs=True, more=False):
    """The C that says how many places there are for each type, and which spot has which. `sites` are the spots that read an element here, as numbers and types,
    `spots` the numbers of all, and `values` for each type the values that are counted, and if any value at all is one of them. Without `pairs`, no fact speaks of ANY2."""
    own = 2 if pairs else 1
    per = {n: [] for n in known}
    for i, n in sites:
        per.setdefault(n, []).append(i)
    L = [x for n, mine in per.items() for x in (f"#define POINTS_{n} {own + min(len(mine), MOST)}\n#define OWN_{n} {own}", f"static u32 P_{n}[POINTS_{n}]; static bool SAME_{n}[POINTS_{n}][POINTS_{n}];")]
    L += [f"#define PAIRS {int(pairs)}", f"#define AT_ANY2(...){' __VA_ARGS__' * (pairs and more)}", *["#define FOLDING"] * bool(folds and counts)]
    if not counts:                                          # this question goes without
        L += [f"#define V{x}_{n} 0" for n, (names, _) in values.items() for x in names]
        values = {}
    for n, (names, every) in values.items():
        first = 1 if every else 0
        L += [f"#define V{x}_{n} {first + i}" for i, x in enumerate(names)] + [f"#define VALUES_{n} {first + len(names)}", f"static bool LESS_{n}[POINTS_{n}][POINTS_{n}]; static void values_{n}(void);"]
    L.append("static void choose(void) {" + " ".join(f"for (u32 k = OWN_{n}; k < POINTS_{n}; k++) P_{n}[k] = nondet_u32(); P_{n}[0] = ANY1; {f'P_{n}[1] = ANY2; ' * pairs}"
                                                         f"for (u32 k = 0; k < POINTS_{n}; k++) for (u32 m = 0; m <= k; m++) SAME_{n}[m][k] = SAME_{n}[k][m] = P_{n}[m] == P_{n}[k];" for n in per) +
             " ".join(f"for (u32 k = 0; k < POINTS_{n}; k++) for (u32 m = 0; m < POINTS_{n}; m++) LESS_{n}[m][k] = P_{n}[m] < P_{n}[k]; values_{n}();" for n in values) + "}")
    there = {i: (n, k) for n, mine in per.items() for k, i in enumerate(mine[:MOST])}
    # A function that is seen through may come here more than once, and only the first time counts. What a fact calls doesn't count, or nothing would be left for the body.
    # A look that this question goes without is another one all the same: it may be at another element, so what is known of the last one says nothing about it.
    L.append("static u32 hush;\n#define HUSH" + " hush++;" * (not more) + "\n#define HEARD" + " hush--;" * (not more))
    for i in sorted(spots):
        if i in there:
            n, k = there[i]
            is_ = f"static bool is{i}; ", f" is{i} = now{i} || i == P_{n}[{k + own}];"                 # a sum may be looked at again at the same end. If it is another one after all, nothing is known
            L.append(f"static bool been{i}, now{i}; {is_[0] * (n in folds)}static void seen{i}(u32 i) {{ now{i} = !been{i} && !hush; been{i} |= !hush; if (now{i}) __CPROVER_assume(i == P_{n}[{k + own}]);{is_[1] * (n in folds)} }}\n"
                     f"static void again{i}(u32 i) {{ if (!been{i}) seen{i}(i); else {{ now{i} = i == P_{n}[{k + own}];{f' is{i} = now{i};' * (n in folds)} }} }}\n"
                     f"#define past{i}() now{i} = 0;{f' is{i} = 0;' * (n in folds)}\n"
                     f"#define SPOT{i}(at_, v, i) (now{i} ? (v).at[{k + own}] : at_(v, i))\n#define PUT{i}(put, set, v, i, e) (now{i} ? set(v, {k + own}, e) : put(v, i, e))"
                     + (f"\n#define FORE{i}(fore, v, j, what, i) (now{i} ? (v).pre[j][{k + own}] : fore(v, j, what, i))" if n in values else f"\n#define FORE{i}(fore, v, j, what, i) fore(v, j, what, i)")
                     + (f"\n#define FO{i}(v, x, or) (is{i} ? OF_##x((v).x[{k + own}], {k + own}) : (or))" if n in folds else ""))
        else:
            L.append(f"#define seen{i}(i)\n#define again{i}(i)\n#define past{i}()\n#define SPOT{i}(at, v, i) at(v, i)\n#define PUT{i}(put, set, v, i, e) put(v, i, e)\n#define FORE{i}(fore, v, j, what, i) fore(v, j, what, i)\n#define FO{i}(v, x, or) (or)")
    L += [f"#define LANES_{n}(...)" + f" for (u32 j = 0; j < VALUES_{n}; j++) __CPROVER_assume(__VA_ARGS__);" * (n in values) for n in dict.fromkeys([*per, *values])]      # nobody may have counted these
    L.append("#define FO(s, v, x, or) FO##s(v, x, or)\n" + ("#define FOLD(j, ...) __VA_ARGS__\n" if folds and counts else "#define FOLD(...)\n") + "#define SPOT(s, at_, v, i) SPOT##s(at_, v, i)\n#define PUT(s, put, set, v, i, ...) PUT##s(put, set, v, i, (__VA_ARGS__))\n#define ELEMENT(k, at_, v, i) (v).at[k]\n#define FORE(s, fore, v, j, what, i) FORE##s(fore, v, j, what, i)\n"
             + ("#define ITEMS(n, x, ...) for (u32 j = 0; j < VALUES_##n; j++) x = x && (__VA_ARGS__);\n"
                "#define LANES(n, ...) LANES_##n(__VA_ARGS__)\n"
                "#define ZEROS(n, j, many) (VAL_##n[j] ? 0 : (many))" if counts else "#define ITEMS(n, x, ...) x = x && nondet_bool();\n#define LANES(...)\n#define ZEROS(n, j, many) 0"))
    return "\n".join([*L, f"#define AGAIN(s, i) {'again##s((u32)(i));' if kinds.get('c') else ''}", *(f"#define SEEN{k}(i, n, j) {'seen##i((u32)(j));' if mine else 'past##i()'}" for k, mine in kinds.items()), "#ifdef NO_FACTS\n#define TAKEN(k, ...)\n#else\n#define TAKEN(k, ...) __VA_ARGS__ k##_now();\n#endif"]) + "\n"
