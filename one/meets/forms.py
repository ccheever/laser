"""C that reads a field without its name, in ways that the compiler doesn't write today. Does the cutter notice each of them?

    python3 -B one/meets/forms.py [--cut OTHER_CUT.py]

`cut.py` reads finished text, and what it doesn't know has to leave the question as it was. Each form below is put into a real question with a promise that is wrong because of `size`, or
because of a place that moves if `size` is gone. `more`, which comes after it, is equal in both. So the whole question leaves the promise open, and if a form slips through, the cut one
says *shown*."""
import importlib.util
import os
import re
import sys
import tempfile
import zlib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

os.environ["LASER_CACHE"] = tempfile.mkdtemp()              # no answer that is known already
HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[1] / "r")]
import laser  # noqa: E402
import stops  # noqa: E402
from question import prelude  # noqa: E402
from questions import questions  # noqa: E402

BASE = """record Three: kind, size, more: u32
fn alike(a, b: Three, x: u32) -> bool:
	needs a.kind == b.kind and a.more == b.more and x > 3
	gives result
	return a.kind +% x >= b.kind +% 1 or a.kind == b.kind
"""
ATTR = "__attribute__((packed, may_alias))"
TAKES = "static u32 peek(T_Three x) "
BOX = f"typedef struct {{ T_Three at_; u32 id_; }} {ATTR} T_Box;\n"
# name: the new helpers. The function then returns `peek(a) == peek(b)`
FORMS = {
    "a union": TAKES + "{ union { T_Three r; u32 w[3]; } u; u.r = x; return u.w[1]; }",
    "a union with a name": "typedef union { T_Three r; u32 w[3]; } U_words;\n" + TAKES + "{ U_words u; u.r = x; return u.w[1]; }",
    "a union in a record": f"typedef struct {{ union {{ T_Three r; u32 w[3]; }} u; }} {ATTR} T_Words;\n" + TAKES + "{ T_Words u; u.u.r = x; return u.u.w[1]; }",
    "a cast": TAKES + "{ return ((u32 *)&x)[1]; }",
    "a cast with brackets": TAKES + "{ return ((u32 *)(&x))[1]; }",
    "two casts": TAKES + "{ return ((u32 *)(u8 *)&x)[1]; }",
    "a cast to two words": TAKES + "{ return ((unsigned char *)&x)[4]; }",
    "a cast to const": TAKES + "{ return ((u32 const *)&x)[1]; }",
    "a cast to a type with a name": "typedef u32 *words;\n" + TAKES + "{ return ((words)&x)[1]; }",
    "a cast in a macro": "#define WORDS(x) ((u32 *)&(x))\n" + TAKES + "{ return WORDS(x)[1]; }",
    "void *": TAKES + "{ const void *p = &x; const u32 *q = p; return q[1]; }",
    "memcpy": TAKES + "{ u32 w[3]; memcpy(w, &x, 12); return w[1]; }",
    "__builtin_memcpy": TAKES + "{ u32 w[3]; __builtin_memcpy(w, &x, 12); return w[1]; }",
    "beside a field": TAKES + "{ return (&x.kind_)[1]; }",
    "a step from a field": TAKES + "{ return *(&x.kind_ + 1); }",
    "a step back": TAKES + "{ return *(&x.more_ - 1); }",
    "its size": TAKES + "{ return sizeof(x) == 12 ? any_u32() : 0; }",
    "where a field is": TAKES + "{ return __builtin_offsetof(T_Three, more_) == 8 ? any_u32() : 0; }",
    "typeof": TAKES + "{ __typeof__(x) y = x; return ((u32 *)&y)[1]; }",
    "a record without a name": TAKES + "{ struct { T_Three r; u32 id; } y; y.r = x; return ((u32 *)&y)[1]; }",
    "made by position": TAKES + "{ T_Three y = { 1, 2, any_u32() }; return y.more_; }",
    "made by position after a name": TAKES + "{ T_Three y = { .kind_ = 1, 2, any_u32() }; return y.more_; }",
    "made by position in a value": TAKES + "{ return ((T_Three){ 1, 2, any_u32() }).more_; }",
    "made by position after a name in a value": TAKES + "{ return ((T_Three){ .kind_ = 1, 2, any_u32() }).more_; }",
    "made by position inside": BOX + TAKES + "{ T_Box y = { .at_ = { 1, 2, any_u32() }, .id_ = 4 }; return y.at_.more_; }",
    "made by position inside, in a value": BOX + TAKES + "{ return ((T_Box){ .id_ = 4, .at_ = { 1, 2, any_u32() } }).at_.more_; }",
    "made by position in an array": TAKES + "{ T_Three y[2] = { { 1, 2, 3 }, { 1, 2, any_u32() } }; return y[1].more_; }",
    "given to a function that isn't known": "u32 __CPROVER_uninterpreted_h(T_Three x);\n" + TAKES + "{ return __CPROVER_uninterpreted_h(x); }",
    "given in a record to a function that isn't known": BOX + "u32 __CPROVER_uninterpreted_h(T_Box x);\n" + TAKES + "{ T_Box y; y.at_ = x; y.id_ = 1; return __CPROVER_uninterpreted_h(y); }",
    "an address given without a cast": "static u32 at1(const u32 *p) { return p[1]; }\n" + TAKES + "{ return at1(&x); }",
}
# The maker of a value limits `size` without its name. The function then returns `a.more == 5`
MAKERS = {
    "a maker with a cast": "__CPROVER_assume(((u32 *)&x)[1] == 5);",
    "a maker with a union": "union { T_Three r; u32 w[3]; } u; u.r = x; __CPROVER_assume(u.w[1] == 5);",
    "a maker with memcpy": "u32 w[3]; memcpy(w, &x, 12); __CPROVER_assume(w[1] == 5);",
}

if __name__ == "__main__":
    way = sys.argv[sys.argv.index("--cut") + 1] if "--cut" in sys.argv else HERE / "cut.py"
    spec = importlib.util.spec_from_file_location("tried", way)
    tried = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(tried)
    with tempfile.TemporaryDirectory() as d:
        Path(d, "base.lsr").write_text(BASE)
        text = zlib.decompress(questions(str(Path(d, "base.lsr")), 1)["base__alike"]).decode()
    asks = lambda t, x: re.subn(r"bool (t\d+) = .*;", lambda m: f"bool {m[1]} = {x};", t, count=1)
    jobs = [(n, asks(text.replace("#undef stops", h + "\n#undef stops", 1), "peek(*p_a) == peek(*p_b)")) for n, h in FORMS.items()]
    jobs += [(n, asks(text.replace("nondet_T_Three();  return x;", f"nondet_T_Three(); {h}  return x;", 1), "(*p_a).more_ == 5")) for n, h in MAKERS.items()]
    assert all(k == 1 and t.count("nondet_T_Three();") == 1 for _, (t, k) in jobs)

    def ask(t):
        x = stops.answer(laser.CBMC, prelude() + t, 20)
        return sorted(map(tuple, x["open"])) if isinstance(x, dict) else x
    with ThreadPoolExecutor(4) as pool:
        got = list(pool.map(lambda j: (j[0], ask(j[1][0]), (c := tried.cut(j[1][0])) == j[1][0], "size_" in c[:c.index("#undef stops")], ask(c)), jobs))
    lost = 0
    for n, whole, same, kept, short in got:
        lost += bool(whole) and short == []
        print(f"{n}: whole {'open' if whole and isinstance(whole, list) else 'shown' if whole == [] else 'refused'}, "
              f"{'left as it was' if same else 'cut, and `size` is kept' if kept else 'cut, and `size` is gone'}{'' if short == whole else ', SHOWN' if short == [] else ', another answer'}")
    print(f"{len(got)} forms. {sum(bool(w) and isinstance(w, list) for _, w, *_ in got)} of them leave the promise open in the whole question, and the cut one shows {lost} of those")
    sys.exit(lost > 0)
