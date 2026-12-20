"""Frozen Ibex3 controls and schedule changes. Use the private common archive."""
import json
import random
import shutil
import sys

from trial import HERE, PINS, REF, extract, frozen, paired_records, read_leaf, verify
from prepare import assemble
if len(sys.argv) != 3:
    raise SystemExit("usage: python3 -B bench.py private-archive --measure|--replay")
from compare import WORK, ROOT, OUT, O5, SRC, build, command, run, save
import results

run.SEED = 26057
assert run.PAIRS == 21
for pos in (16, 32, 48, 64):
    run.CASES[f"hit{pos}"] = (b'"' + b'a'*pos + b'\\n' + b'b'*(142-pos) + b'"', 4096)
order = [16, 32, 48, 64] * 16
random.Random(run.SEED).shuffle(order)
for pos in set(order):
    data = run.CASES[f"hit{pos}"][0]
    assert len(data) == 146 and data[1:].index(b"\\") == pos
run.CASES["mixed64"] = (b'[' + b','.join(run.CASES[f"hit{x}"][0] for x in order) + b']', 64)
ARMS = ("shipping", "repeat", "k", "matched", "expert", "tuned", "delegate", *PINS)
results.ARMS = run.ARMS = build.ARMS = ARMS
results.CONTRASTS = [("repeat", "shipping"), ("k", "matched"), ("k", "shipping"),
                     ("exact", "delegate"), ("late", "exact"), ("serial", "exact"),
                     ("rename", "exact"), ("split", "exact"), ("late", "rename"), ("serial", "rename")]
results.CONTRASTS += [(a, b) for a in PINS for b in ("shipping", "matched", "tuned", "expert")]


NOISE = (("repeat", "shipping"), ("exact", "delegate"))


def probes(meta):
    # Test the machine return itself. An adapter could hide a wrong prefix result.
    text = (SRC/"json_helpers.rs").read_text()
    a = text.index("pub(crate) fn scan_json_string_ascii(")
    b = text.index("\n}\n", text.index("unsafe fn scan_json_string_ascii_neon("))
    (WORK/"shipping.rs").write_text(text[a:b+2]+"\n")
    shutil.copyfile(SRC/"simd.rs", WORK/"simd.rs")
    adapter = (O5/"vm/adapter.rs").read_text()
    assert adapter.count("fn prefix(") == 1
    (WORK/"adapter.rs").write_text(adapter.replace("fn prefix(", "pub fn prefix("))
    main = (O5/"vm/check.rs").read_text()
    assert main.count("cases += 1;") == 1
    main = main.replace("cases += 1;", """
        let high = bytes.iter().position(|&b| b >= 128).unwrap_or(bytes.len());
        assert_eq!(adapter::prefix(bytes), stop.min(high));
        cases += 1;""")
    (WORK/"staged.rs").write_text(main)
    for arm in PINS:
        leaf = meta[arm+"_a"]["leaf"]
        obj = WORK/"probe-staged.o"
        assemble(bytes.fromhex(leaf["hex"]), 0, obj)
        exe = WORK/f"probe-{arm}"
        command("rustc", "--edition=2024", "-O", "-Ctarget-cpu=native", "-Cpanic=abort",
                f"-Clink-arg={obj}", "staged.rs", "-o", exe)
        live = read_leaf(exe, arm)
        assert live["hex"] == leaf["hex"] and live["bl"]
        count = int(command(exe))
        assert count == 4731009
        print(arm, count, "direct and adapter cases", flush=True)


def check(meta):
    controls = json.loads((REF/"build.json").read_text())
    controls.update(json.loads((REF/"placement/build.json").read_text()))
    for p in "ab":
        controls["repeat_"+p] = controls["shipping_"+p]
    pinned = controls | meta
    for arm in ARMS:
        for p in "ab":
            key = arm+"_"+p
            assert build.digest(WORK/key) == pinned[key]["sha256"], key
    expected = run.answers(WORK/"shipping_a")
    for arm in ARMS:
        for p in "ab":
            assert run.answers(WORK/f"{arm}_{p}") == expected
    return expected


def measure(record):
    assert extract(ROOT) == record
    dest = OUT/"staged"
    dest.mkdir()
    save(dest/"build.json", record)
    probes(record["images"])
    save(dest/"answers.json", check(record["images"]))
    print("24 entries x 18 cases matched. Starting timing.", flush=True)
    run.measure(WORK, dest)
    assert extract(ROOT) == record
    assert check(record["images"]) == json.loads((dest/"answers.json").read_text())
    results.summarize(dest, dest/"ratios.csv", NOISE)


if __name__ == "__main__":
    if sys.argv[2] == "--measure":
        record = extract(ROOT)
        assert json.loads((OUT/"staged.json").read_text()) == dict(freeze=frozen(), linked=record)
        verify(record)
        measure(record)
    elif sys.argv[2] == "--replay":
        paired_records()
        run.validate_answers(json.loads((HERE/"results/answers.json").read_text()))
        OUT.mkdir(exist_ok=True)
        for directory in ("results", "repeat"):
            folder = HERE/directory
            dest = OUT/f"{directory}-replayed.csv"
            results.summarize(folder, dest, NOISE)
            assert dest.read_bytes() == (folder/"ratios.csv").read_bytes()
    else:
        raise ValueError(sys.argv[2])
