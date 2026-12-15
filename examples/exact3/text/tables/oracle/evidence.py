"""Derive rung counts only after the full run exits successfully."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess

d = Path(os.environ["TMPDIR"])
pin = os.environ.get("COMPILER_PIN")
if not pin:
    compiler = Path(shutil.which(os.environ["LASER"]))
    pin = "sha256:" + hashlib.sha256(compiler.read_bytes()).hexdigest()
reference = os.environ.get("EXACT3_PIN", "fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f")
assert reference == "fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f"
diff = (d / "differential.log").read_text()
integration = (d / "integration.log").read_text()


def tests(log):
    rows = re.findall(r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored", log)
    assert rows
    return dict(zip(("passed", "ignored"), (sum(map(int, col)) for col in zip(*rows))))


lean = {}
for name in ("native64", "wasm32"):
    v = json.loads((d / (name + ".json")).read_text())
    assert v["ok"] and v["lean_certify_ok"] and v["verification_mode"] == "lean4"
    assert v["counterexamples"] == 0
    sites = v["lean_total_sites"]
    approved = v["lean_approved_sites"]
    lean[name] = dict(approved=approved, total=sites, residual=sites-approved, counterexamples=0)
parts = json.loads((d / "arms.json").read_text())
assert sum(parts.values()) == 226
mutants = [name for name, raw in re.findall(r'^(\w+) (\{"ok":false,.*\})$', diff, re.M)
           if json.loads(raw)["failed"] > 0]
assert len(set(mutants)) == 45
assert len(mutants) == 45
variants = re.findall(r"^UCD variant (\S+) expected (\w+)$", diff, re.M)
assert len(variants) == 31
probes = re.findall(r"^Adapter refused (\w+) mutation$", integration, re.M)
assert probes == ["length", "element", "start"]
for message in ("All UCD variants agreed", "Native index and non-scalar sweeps agreed",
                "Regenerated all five K files from reconstructed inputs",
                "Invalid glyphs trapped on both targets", "expected.bin 1124203 rows", "checked.bin 1124203 rows",
                "wasm32 matched 1124203 inputs", "K matched 13 properties",
                "Wasm K matched 13 properties", "Checked all 1112064 Unicode scalar values"):
    assert message in diff, message
reference_tests = tests(diff.split("expected.bin ")[0])
assert reference_tests == dict(passed=6, ignored=1)
sections = re.split(r"^Integrated (\w+)$", integration, flags=re.M)
integrated = {k: tests(s) for k, s in zip(sections[1::2], sections[2::2])}
assert integrated["crate"] == dict(passed=6, ignored=1)
assert integrated["engine"] == dict(passed=81, ignored=7)
assert integrated["reconstructed"]["passed"] == 1
assert "Checked all 1112064 Unicode scalar values and rejected 13 seeded mismatches" in integration
official_hashes = {}
if os.environ.get("EXACT_UCD_DIR"):
    assert integrated["official"] == dict(passed=1, ignored=0)
    assert diff.count("Checked all 1112064 Unicode scalar values") == 2
    assert integration.count("Checked all 1112064 Unicode scalar values") == 2
    assert diff.count("\nK matched 13 properties") == 2
    assert diff.count("Wasm K matched 13 properties") == 2
    assert "Regenerated all five K files from official inputs" in diff
    for line in Path("oracle/ucd18.sha256").read_text().splitlines():
        expected, name = line.split()
        data = (Path(os.environ["EXACT_UCD_DIR"]) / name).read_bytes()
        official_hashes[name] = hashlib.sha256(data).hexdigest()
        assert official_hashes[name] == expected
    assert len(official_hashes) == 12
glyph_cases = json.loads(re.search(r"Invalid glyphs trapped on both targets (.*)", diff)[1])
glyph_mutants = re.findall(r"Glyph probe refused (\w+) on native64 and wasm32", diff)
assert len(glyph_cases) == 8 and glyph_mutants == ["n3", "n3b", "n3c"]
evidence = {
    "ok": True, "crate": "exact-text-tables", "rust_pin": reference, "compiler_pin": pin,
    "rustc": subprocess.check_output(["rustc", "--version"], text=True).strip(),
    "host": f"{platform.system()} {platform.release()} {platform.machine()}",
    "command": "bash check.sh", "official_ucd": bool(official_hashes),
    "official_ucd_sha256": official_hashes,
    "rungs": {
        "1": {"commands": ["bash oracle/library.sh",
                           "laser verify tables.lsrk --target={native64,wasm32} --lean --json",
                           "laser build tables.lsrk --lean --release --target=native64 --emit-abi native",
                           "laser build tables.lsrk --lean --release --target=wasm32 -o tables.wasm"],
              "library": lean},
        "2": {"commands": ["bash oracle/run.sh", "bash oracle/record.sh",
                           "python3 oracle/replay.py", "python3 oracle/three.py",
                           "laser test <part>.lsrk --target=native64 --json",
                           "python3 oracle/mutate.py", "./check", "node oracle/wasm.mjs",
                           "bash oracle/ucd.sh", "python3 oracle/variants.py",
                           "python3 oracle/regenerate.py", "python3 oracle/corrupt.py"],
              "oracle_tests": reference_tests, "vectors": 1124203,
              "vectors_sha256": hashlib.sha256((d / "expected.bin").read_bytes()).hexdigest(),
              "unit_inputs": 59, "integration_seed": 1, "boundaries": 31, "random": 10000,
              "random_seed": "0x18c0ffee", "complete_range": 1114112,
              "tests_per_arm": sum(parts.values()), "parts": parts,
              "arms": ["native-o3", "native-asan-ubsan", "pilot"],
              "native64_abi_rows": 1124203, "wasm32_rows": 1124203,
              "mutations_refused": len(mutants), "mutations": mutants,
              "corrupt_glyphs": [dict(cp=hex(cp), target=hex(target), kind=kind)
                                 for cp, _, target, kind in glyph_cases],
              "glyph_mutations_refused": glyph_mutants, "regenerated_files": 5,
              "official_regenerated_files": 5 if official_hashes else 0,
              "native_audit_sweeps": True, "ucd_variants": dict(variants),
              "reconstructed_ucd": {"readers": ["Rust", "native64", "wasm32"],
                                    "scalars": 1112064, "properties": 13, "seeds_rejected": 13}},
        "3": {"commands": ["bash oracle/adapter/run.sh",
                           "cargo test --offline --locked -p exact-text-tables",
                           "cargo test --offline --locked -p exact-text",
                           "cargo test --offline --locked -p exact-text-tables --test ucd_roundtrip unicode_full -- --ignored --nocapture"],
              "adapter_mutations_refused": probes, "dependent": "exact-text", "tests": integrated}
    }
}
Path("evidence.json").write_text(json.dumps(evidence, indent=2) + "\n")
print("evidence.json written", integrated)
