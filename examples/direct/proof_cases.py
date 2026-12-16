"""Offline positive and negative controls for LLP 0046.019 on Darwin Arm64."""
import copy
import shutil
import subprocess
import tempfile
from pathlib import Path

from prove import LASER, LEAN, MODEL, check_axioms, literal, observe, proof, query, require, script

HERE = Path(__file__).resolve().parent


def rejects(reason, fn, *args):
    try:
        fn(*args)
    except ValueError as e:
        require(reason in str(e), f"unexpected refusal: {e}")
    else:
        raise ValueError(f"missing refusal: {reason}")


def suite(file, names):
    packets = [query(HERE / (file + ".lsrk"), name) for name in names.split()]
    report = proof(packets)
    require(report["evidence"] == "model_equivalence" and not report["caller_verified"], file)
    print("proved", file, names)
    return packets


def linked(work, leaves):
    for name in ("bits.lsrk", "main.rs"):
        shutil.copyfile(HERE / name, work / name)
    subprocess.run([LASER, "build", "bits.lsrk", "--release", "--check-asm", "--emit-abi", ".",
                    "--static-lib", "libbits.a", "--json"], cwd=work, check=True, stdout=subprocess.PIPE)
    subprocess.run(["rustc", "--edition=2024", "-C", "opt-level=3", "-C", "panic=abort",
                    "-L", ".", "-l", "static=bits", "main.rs", "-o", "run"], cwd=work, check=True)
    exe = work / "run"
    data = exe.read_bytes()
    report = observe(data, leaves, None)
    bad = copy.deepcopy(leaves[0])
    bad["code"][0]["expected_word"] = "0x00000000"
    rejects("missing requested sequence", observe, data, [bad], None)
    rejects("Mach-O", observe, data[:12] + bytes(4) + data[16:], leaves, None)
    subprocess.run([exe, "0"], check=True, stdout=subprocess.PIPE)
    require(data == exe.read_bytes(), "image changed")
    print("checked leaves and Rust", report["sha256"])


def edits(work):
    path = work / "edit.lsrk"
    text = (HERE / "windows.lsrk").read_text()
    loads = '"ldr q3, [x9, #48]" "ldr q0, [x9]"'
    require(loads in text, "missing load pair")
    path.write_text(text.replace(loads, '"ldr q0, [x9]" "ldr q3, [x9, #48]"').replace("x9", "x13"))
    proof([query(path, "high64")])
    path.write_text('fn ident(a:u64) -> u64:\n  unsafe asm arm64 fixed "ret"\n  facets no_gc\n  return a\n')
    proof([query(path, "ident")])
    print("proved reordered loads, new base and identity leaf")
    for file, name, old, new, args in (
            ("windows", "high16", "0x8080808080808080", "0x8080808080808000", [128, 0]),
            ("placement", "difference", "inputs x12 x15", "inputs x15 x12", [1, 2, 1, 0, 0, 0]),
            ("bits", "minimum", "x0, x1, lo", "x0, x1, hs", [1, 2]),
            ("windows", "high64", "v0.16b, v3.16b", "v0.16b, v0.16b", [0] * 7 + [1 << 63])):
        text = (HERE / (file + ".lsrk")).read_text()
        require(old in text, "missing mutation site")
        path.write_text(text.replace(old, new, 1))
        packets = [query(path, name)]
        rejects("Lean did not close", proof, packets)
        require(proof(packets, args)["evidence"] == "model_counterexample", name)
        print("distinguished", name, args)


def negative(p, high):
    # Compare the public conclusion with deliberately weaker predicates.
    model = MODEL.read_text()
    for old, new in (("agree (portable p) (machine p)", "True"),
                     ("k.map (eval w) = a.map (eval w)", "k.map (eval w) = k.map (eval w)"),
                     ("| _, _ => False", "| _, _ => True")):
        require(old in model, "missing claim")
        src = script(model.replace(old, new, 1), [p])
        out = subprocess.run(["lean", "--stdin"], cwd=LEAN, text=True, input=src,
                             capture_output=True, timeout=60)
        require(out.returncode == 1 and "error:" in out.stdout, f"accepted {new}")
    for bad in [dict(p, reads_nzcv=False), dict(p, writes_nzcv=False), dict(high, register_writes=[])]:
        rejects("unsupported machine computation", proof, [bad])
    rejects("invalid portable computation", proof, [dict(high, read_bytes=32)])
    bad = copy.deepcopy(high)
    bad["code"][2]["expected_word"] = "0x0e003c8a"  # reserved lane width
    rejects("unsupported machine computation", proof, [bad])
    bad = copy.deepcopy(high)
    bad["proof_input"]["nodes"][0] = ["read", 1]
    rejects("invalid portable computation", proof, [bad])
    bad["code"][0]["expected_word"] = "0x00000000"
    rejects("invalid portable computation", proof, [bad])
    rejects("Lean did not close", proof, [bad], [0, 0])
    rejects("K signature", literal, dict(p, proof_input=dict(p["proof_input"], params=["u64"])))
    label = "'Laser.Machine.result0'"
    require(check_axioms(f"{label} does not depend on any axioms", 1) == [[]], "axiom-free")
    rejects("incomplete", check_axioms, "", 1)
    for dep in ("sorryAx", "Lean.ofReduceBool"):
        rejects("disallowed", check_axioms, f"{label} depends on axioms: [{dep}]", 1)
    print("weakened claims, invalid computations, effects, signature and axiom failures refused")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="laser-proof-") as wd:
        leaves = suite("bits", "mix ordered shape rotate_mask last minimum add_if_fits")
        linked(Path(wd), leaves)
        suite("placement", "difference lower last_byte first_byte unchanged select")
        windows = suite("windows", "high16 high64")
        edits(Path(wd))
        negative(leaves[-2], windows[0])
