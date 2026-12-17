"""Pair both replacement archives with the established Ibex3 and Rust controls."""
from pathlib import Path
import os
import re
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "lanes"))
import bench
from bench import study


def trial():
    s = (bench.HERE/"trial.rs").read_text()
    for new, old, func in (("record", "out_pair", "pair"), ("batch", "out_split", "run")):
        label = f'("{old}", &mut || {{\n                        apply!($apply, |s| edge::value_{func}('
        assert s.count(label) == 1
        s = s.replace(label, label.replace(old, "by_"+new).replace("edge::value_"+func, new+"::value_pair"))
        s = f'#[path = "{new}/next/read.rs"] mod {new};\n' + s
        s = s.replace("            pair30(rows),", f"            {new}::value_pair(input).unwrap(),\n            pair30(rows),")
        s = s.replace("        assert!(edge::value_pair", f"        assert!({new}::value_pair(input).is_err());\n        assert!(edge::value_pair")
        s = s.replace("        let got = lanes::checksum", f"""        assert_eq!({new}::checksum(input,a,b,i as u64).ok(),
                   lanes::checksum(input,a,b,i as u64).ok());
        let got = lanes::checksum""")
        assert s.count(new+"::value_pair(") == 3 and s.count(new+"::checksum(") == 1
    return s


def inspect(w, path, symbol):
    text = study.command(["llvm-objdump", "--disassemble-symbols=_"+symbol, path], w)
    rows = re.findall(r"^\s*([a-f0-9]+):\s+([a-f0-9]{8})\s", text, re.M)
    start = int(rows[0][0], 16)
    assert [int(a, 16) for a, _ in rows] == [start+4*i for i in range(len(rows))]
    assert not re.search(r"\b(bl|blr|sp)\b", text)
    return start, [op for _, op in rows]


def run(w):
    # The inlined K comparison consumes two of the seven archive slots.
    # Retain the same rotation, controls, producer and number of observations.
    bench.ORDER = ["carry", "fast", "wide", "scalar", "record/next", "batch/next", "repeat"]
    for memory in (True, False):
        args, apps = study.applications(w, Path(os.environ["IBEX3"]).resolve(), memory)
        bench.link(w, args, apps, memory, trial())
    exes = [w/f"order{i}" for i in range(4)]
    for arm in ("record", "batch"):
        for fn in ("value_pair", "checksum"):
            sym = f"{arm}_{fn}"
            _, words = inspect(w, f"{arm}/next/lib.a", sym)
            linked = [inspect(w, exe, sym) for exe in exes]
            assert all(seq == words for _, seq in linked)
            assert len({addr for addr, _ in linked}) > 1
            print(sym, len(words), "instructions")
    for exe in exes:
        study.command([exe, "check"], w)
    with (w/"samples.csv").open("x") as out:
        print("link,trial,app,case,arm,ns", file=out)
        for trial_id in range(32):
            for j in range(4):
                i = (trial_id+j) % 4
                sample = study.command([exes[i], str(trial_id), *apps], w)
                assert len(sample.splitlines()) == 96
                for line in sample.splitlines():
                    print(i, line, sep=",", file=out)
            out.flush()


if __name__ == "__main__":
    assert __debug__
    run(Path(sys.argv[1]).resolve())
