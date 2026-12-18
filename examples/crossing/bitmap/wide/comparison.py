"""Run with the fresh build tree from trial.py and the frozen libyuv checkout."""
from pathlib import Path
import hashlib
import random
import sys

from trial import ARMS, HERE, base, change, run

ORDERS = ["first", "last"]
LINKS = range(4)
# 20 entries. Each gets every timed position in both directions.
TRIALS = range(40)


def driver():
    # Keep the original ABI, scalar oracle and case set. Replace just the
    # competitors and schedule and add the new capacity boundaries.
    text = (HERE.parent/"driver.c").read_text()
    decl = ["extern Pair matched(Slice, Slice);"]
    rows = []
    for a in ARMS:
        for p in ("", "portable_"):
            symbol = p+a+"_value_different"
            decl.append("extern Pair "+symbol+"(Slice, Slice);")
            rows.append('    {"'+("p" if p else "")+a+'", '+symbol+', 0},')
    text = text[:text.index("extern Pair blue")] + "\n".join(decl)+"\n"+text[text.index("extern Pair natural"):]
    text = change(text, '    {"blue", blue_value_different, 0}, {"gold", gold_value_different, 0},',
                  "\n".join(rows))
    text = text[:text.index('    {"blue_repeat"')]+'''    {"matched", matched, 0}, {"repeat", wide_value_different, 0}
'''+text[text.index("};\nenum { N"):]
    text = change(text, "16384+128", "32768+128")
    text = change(text, "    unsigned sizes[] = {4,", """    const unsigned steps[] = {511,512,513,1022,1023,1024,2046,2047,2048};
    for (unsigned i = 0; i < sizeof(steps)/sizeof(*steps); i++)
        for (unsigned tail = 0; tail < 4; tail++) {
            unsigned n = 16*steps[i]+4*tail;
            check((Slice){a+1,n}, (Slice){b+2,n});
            check((Slice){b,n}, (Slice){b+1,n});
        }
    unsigned sizes[] = {4,""")
    text = change(text, "4096, 32768};", "4096, 32768, 262144};")
    text = change(text, "k < 4;", "k < 5;")
    text = change(text, "sizes[(k+trial)%4]", "sizes[(k+trial)%5]")
    text = change(text, "a+(trial%2)", "a+((trial/4)%2)")
    text = change(text, "            measure(t,x,y,64,want);", """            if (t.direct && bytes>32768) continue;
            measure(t,x,y,64,want);""")
    return text


def controls(w, yuv):
    source = yuv/"source/compare_neon64.cc"
    assert hashlib.sha256(source.read_bytes()).hexdigest() == base.LIBYUV
    run(w, "clang++", "-mcpu=native", "-O3", "-I", yuv/"include", "-c", source, "-o", "yuv.o")
    run(w, "rustc", "--edition=2024", "-Copt-level=3", "-Ctarget-cpu=native", "-Cpanic=abort",
        "--crate-type=lib", "--emit=obj", HERE/"matched.rs", "-o", "rust.o")
    (w/"driver.c").write_text(driver())
    cc = ["clang", "-mcpu=native", "-O3", "-Wall", "-Wextra", "-Werror"]
    run(w, *cc, "-c", "driver.c", "-o", "driver.o")
    run(w, *cc, HERE/"negative.c", *(a+"/"+m+"/lib.a" for a in ("overflow","merge")
                                  for m in ("native","portable")), "-o", "wrong")
    print(run(w, w/"wrong").strip())


def measure(w):
    rng = random.Random(132)
    with (w/"samples.csv").open("x") as out:
        print("order,link,trial,bytes,arm,ns", file=out)
        for trial in TRIALS:
            jobs = [(o,i) for o in ORDERS for i in LINKS]
            rng.shuffle(jobs)
            for o,i in jobs:
                rows = run(w,w/(o+str(i)),str(trial)).splitlines()
                assert len(rows)==5*20-2
                for row in rows:
                    print(o,i,trial,row,sep=",",file=out)
            out.flush()


if __name__ == "__main__":
    assert __debug__
    w = Path(sys.argv[1]).resolve()
    controls(w, Path(sys.argv[2]).resolve())
    base.ARMS = ARMS
    base.ENTRIES = {a+"/native/lib.a": [a+"_value_different"] for a in ARMS}
    base.ENTRIES["rust.o"] = ["natural", "tuned", "matched"]
    base.ENTRIES["yuv.o"] = ["HammingDistance_NEON", "HammingDistance_NEON_DotProd"]
    base.link(w)
    measure(w)
