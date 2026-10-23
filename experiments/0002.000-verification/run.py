#!/usr/bin/env python3
"""Run the source-bound codec comparison and its maintenance controls."""
import argparse
import hashlib
import json
import random
import re
import resource
import subprocess
import sys
import tempfile
import time
from pathlib import Path


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
SOURCE = ROOT / "examples/key_encoder/codec.lsr"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def input_hashes():
    files = set(HERE.glob("*.py")) | set((HERE / "bridge/src").glob("*.rs"))
    files.update([HERE / "bridge/extract.py", HERE / "bridge/Cargo.toml", HERE / "bridge/Cargo.lock",
                  ROOT / "Cargo.toml", ROOT / "Cargo.lock", ROOT / "std/prelude.lsr", SOURCE,
                  ROOT / "target/debug/laser"])
    files.update((ROOT / "crates").glob("*/src/**/*.rs"))
    files.update((ROOT / "crates").glob("*/Cargo.toml"))
    return {str(p.relative_to(ROOT)): digest(p) for p in sorted(files)}


def invoke(command, log, timeout=600):
    started = time.monotonic()
    before = resource.getrusage(resource.RUSAGE_CHILDREN)
    process = subprocess.Popen(command, cwd=ROOT, stdout=subprocess.PIPE,
                               stderr=subprocess.PIPE, text=True)
    try:
        stdout, stderr = process.communicate(timeout=timeout)
        code = process.returncode
    except subprocess.TimeoutExpired:
        process.kill()
        stdout, stderr = process.communicate()
        stderr += "\nTIMEOUT\n"
        code = 124
    after = resource.getrusage(resource.RUSAGE_CHILDREN)
    log.write_text(stdout)
    log.with_suffix(".stderr.log").write_text(stderr)
    return {"command": [str(part) for part in command], "exit": code,
            "pid": process.pid, "seconds": time.monotonic() - started,
            "cpu_seconds": after.ru_utime + after.ru_stime - before.ru_utime - before.ru_stime,
            "children_maxrss_highwater": after.ru_maxrss,
            "log": log.name}


def binding_matches(ir, source):
    return ir["source"]["sha256"] == digest(source)


def assertion_failed(log):
    records = [json.loads(line) for line in log.read_text().splitlines()]
    return any(r.get("kind") == "test" and r.get("status") == "failed" and
               "E_ASSERT_FAILED" in (r.get("message") or "") for r in records)


def fresh_report(path, run):
    if run["exit"] != 0 or not path.is_file():
        return {"status": "run-failed", "arms": [], "error": "no successful fresh proof report"}
    try:
        return json.loads(path.read_text())
    except (OSError, ValueError):
        return {"status": "run-failed", "arms": [], "error": "invalid proof report"}


def sample_values():
    values = {-(1 << 63), (1 << 63) - 1, -1, 0, 1}
    for bit in range(0, 64, 8):
        for delta in (-1, 0, 1):
            for sign in (-1, 1):
                n = sign * (1 << bit) + delta
                if -(1 << 63) <= n < 1 << 63:
                    values.add(n)
    rng = random.Random(20261023)
    values.update(rng.randrange(-(1 << 63), 1 << 63) for _ in range(32))
    return sorted(values)


def pilot_fixture(ir, codec, directory, mistranslate=False):
    from codec_terms import decode_int, encode_int
    directory.mkdir()
    (directory / "codec.lsr").write_bytes(codec.read_bytes())
    (directory / "package.json").write_text(
        '{"name":"verification-pilot","laser":{"edition":"2026","profile":"systems"}}\n')
    cases = []
    for n in sample_values():
        wire = list(encode_int(ir, n))
        if mistranslate and n == -1:
            # Simulate a translator using truncating division for arithmetic shift.
            wire[1] = 128
        cases.append("(" + str(n) + ", [" + ", ".join(map(str, wire)) + "])")
    rng = random.Random(701)
    payloads = [[0] * 8, [255] * 8, [128] + [0] * 7]
    payloads += [[rng.randrange(256) for _ in range(8)] for _ in range(32)]
    decoder_checks = []
    for payload in payloads:
        expected = decode_int(ir, payload)
        wire = [ir["decode"]["tag"]] + payload
        decoder_checks.append("  assert decode([" + ", ".join(map(str, wire)) +
                              "]) == Some([Value.Int(" + str(expected) + ")])")
    source = '''#[profile(systems)]
test "source-derived integer model agrees with Pilot samples" {
  let cases: List<(i64, List<u8>)> = [CASES]
  for (number, expected) in cases {
    let mut actual: List<u8> = List.empty()
    encode([Value.Int(number)], actual)
    assert actual == expected
    assert decode(actual) == Some([Value.Int(number)])
  }
DECODER
}
'''.replace("CASES", ", ".join(cases)).replace("DECODER", "\n".join(decoder_checks))
    (directory / "model_tests.lsr").write_text(source)
    return {"integer_cases": len(cases), "payload_cases": len(payloads),
            "seed": 20261023, "payload_seed": 701}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", type=Path)
    parser.add_argument("--timeout-ms", type=int, default=5000)
    parser.add_argument("--seeds", default="17,29,43")
    args = parser.parse_args()
    output = args.output.resolve() if args.output else Path(tempfile.mkdtemp(prefix="laser-codec-proof-"))
    if output.exists() and any(output.iterdir()):
        parser.error("output directory must be new or empty; choose a fresh --output")
    output.mkdir(parents=True, exist_ok=True)
    started = time.monotonic()
    result = {"source_sha256": digest(SOURCE), "seeds": args.seeds,
              "timeout_ms": args.timeout_ms, "runs": [], "controls": {},
              "input_hashes_before": input_hashes()}
    build = invoke(["cargo", "build", "--manifest-path", str(HERE / "bridge/Cargo.toml")],
                   output / "bridge-build.log")
    result["bridge_build"] = build
    if build["exit"]:
        raise SystemExit("bridge build failed; see " + str(output / "bridge-build.log"))
    original = SOURCE.read_text()
    variants = {
        "original": original,
        "rename": re.sub(r"\bshift\b", "shift_bits", original),
        "reassociate": original.replace("((7 - i) * 8)", "(56 - i * 8)"),
        "wrong_order": original.replace("((7 - i) * 8)", "(i * 8)"),
        "unsupported_effect": original.replace("let byte = n >> shift & 255",
                                                "out.push(99)\n          let byte = n >> shift & 255"),
        "absolute_high_index": original.replace("(input[offset] ^ 128)", "(input[0] ^ 128)"),
        "absolute_loop_index": original.replace("n = n * 256 + input[offset] as i64",
                                                 "n = n * 256 + input[0] as i64"),
        "absolute_cursor_branch": original.replace(
            "let high = (input[offset] ^ 128) as i64",
            "let high = if offset == 0 { (input[offset] ^ 128) as i64 } else { 0 as i64 }"),
        "changed_length_guard": original.replace("input.len() - offset < 8",
                                                  "input.len() - offset < 9"),
    }
    assert all(text != original for name, text in variants.items() if name != "original")
    extraction = {}
    for name, text in variants.items():
        source = output / (name + ".lsr")
        source.write_text(text)
        path = output / (name + ".ir.json")
        record = invoke([sys.executable, str(HERE / "bridge/extract.py"), str(source)],
                        output / (name + ".extract.log"))
        extraction[name] = record
        if not record["exit"]:
            ir = json.loads((output / record["log"]).read_text())
            path.write_text(json.dumps(ir, indent=2) + "\n")
            if not binding_matches(ir, source):
                raise RuntimeError("source binding failed for " + name)
    result["extraction"] = extraction
    original_ir = json.loads((output / "original.ir.json").read_text())
    result["controls"]["stale_source_binding"] = {
        "detected": not binding_matches(original_ir, output / "wrong_order.lsr"),
        "mechanism": "SHA256 of exact source bytes differs; not a translation proof"}
    stale = json.loads(json.dumps(original_ir))
    stale["source"]["path"] = str(output / "wrong_order.lsr")
    (output / "stale.ir.json").write_text(json.dumps(stale, indent=2) + "\n")
    stale_run = invoke([sys.executable, str(HERE / "codec_proofs.py"), "--ir",
                        str(output / "stale.ir.json"), "--output", str(output / "stale.json")],
                       output / "stale.log")
    stale_report = fresh_report(output / "stale.json", stale_run)
    result["controls"]["stale_source_binding"].update(
        stale_run, detected=stale_report.get("status") == "binding-rejected" and
        "hash mismatch" in stale_report.get("error", "") and not stale_report.get("arms"))
    result["controls"]["unsupported_effect"] = {"detected": extraction["unsupported_effect"]["exit"] != 0}
    for name in ("absolute_high_index", "absolute_loop_index", "absolute_cursor_branch", "changed_length_guard"):
        if extraction[name]["exit"]:
            result["controls"][name] = {"detected": True, "stage": "source-extraction"}
        else:
            run = invoke([sys.executable, str(HERE / "codec_proofs.py"), "--ir",
                          str(output / (name + ".ir.json")), "--output", str(output / (name + ".json"))],
                         output / (name + ".proof.log"))
            rejected = fresh_report(output / (name + ".json"), run)
            result["controls"][name] = dict(
                run, detected=rejected.get("status") == "binding-rejected" and not rejected.get("arms"),
                stage="proof-fragment-validation")
    seeds = [int(s) for s in args.seeds.split(",")]
    paired = [("original", seed) for seed in seeds]
    paired += [(variant, seeds[0]) for variant in ("rename", "reassociate", "wrong_order")]
    rng = random.Random(91)
    rng.shuffle(paired)
    for trial, (variant, seed) in enumerate(paired):
        if extraction[variant]["exit"]:
            result["runs"].append({"variant": variant, "seed": seed, "status": "bridge-rejected"})
            continue
        stem = variant + "-" + str(seed)
        arms = ["arithmetic", "bitvector"]
        if trial % 2:
            arms.reverse()
        command = [sys.executable, str(HERE / "codec_proofs.py"), "--ir",
                   str(output / (variant + ".ir.json")), "--output", str(output / (stem + ".json")),
                   "--arms", ",".join(arms), "--seed", str(seed),
                   "--timeout-ms", str(args.timeout_ms)]
        run = invoke(command, output / (stem + ".log"), timeout=600)
        run.update({"variant": variant, "seed": seed, "arms": arms,
                    "result": stem + ".json"})
        result["runs"].append(run)
        print(json.dumps(run), flush=True)
    pilot = {}
    with tempfile.TemporaryDirectory(prefix="laser-verification-fixtures-") as temp:
        for variant in ("original", "rename", "reassociate"):
            if extraction[variant]["exit"]:
                continue
            ir = json.loads((output / (variant + ".ir.json")).read_text())
            directory = Path(temp) / variant
            cases = pilot_fixture(ir, output / (variant + ".lsr"), directory)
            run = invoke([str(ROOT / "target/debug/laser"), "test", str(directory)],
                         output / (variant + ".pilot.log"))
            pilot[variant] = dict(run, **cases)
        directory = Path(temp) / "mistranslated"
        pilot_fixture(original_ir, SOURCE, directory, mistranslate=True)
        run = invoke([str(ROOT / "target/debug/laser"), "test", str(directory)],
                     output / "mistranslation.pilot.log")
        result["controls"]["mistranslated_model"] = dict(run, detected=assertion_failed(output / run["log"]),
                                                         witness=-1)
        for variant in ("wrong_order", "absolute_high_index", "absolute_loop_index",
                        "absolute_cursor_branch", "changed_length_guard"):
            directory = Path(temp) / variant
            directory.mkdir()
            (directory / "codec.lsr").write_bytes((output / (variant + ".lsr")).read_bytes())
            for filename in ("package.json", "tests.lsr"):
                (directory / filename).write_bytes((SOURCE.parent / filename).read_bytes())
            run = invoke([str(ROOT / "target/debug/laser"), "test", str(directory)],
                         output / (variant + ".pilot.log"))
            result["controls"][variant + "_pilot"] = dict(
                run, detected=assertion_failed(output / run["log"]))
    result["pilot_differential"] = pilot
    result["seconds"] = time.monotonic() - started
    result["tool_hashes"] = {str(p.relative_to(HERE)): digest(p) for p in
                             list(HERE.glob("codec*.py")) + [Path(__file__).resolve()]}
    result["controls_detected"] = all(control["detected"] for control in result["controls"].values())
    result["pilot_samples_passed"] = len(pilot) == 3 and all(r["exit"] == 0 for r in pilot.values())
    positives = []
    negatives = []
    for run in result["runs"]:
        if "result" not in run:
            positives.append(False)
            continue
        report = fresh_report(output / run["result"], run)
        if run["variant"] == "wrong_order":
            negatives.append(len(report["arms"]) == 2 and all(
                any(g["goal"] == "G01" and g["status"] == "counterexample" for g in arm["goals"])
                for arm in report["arms"]))
        else:
            positives.append(len(report["arms"]) == 2 and all(
                len(arm["goals"]) == 4 and all(g["status"] == "proved" for g in arm["goals"])
                for arm in report["arms"]))
    result["positive_goals_passed"] = bool(positives) and all(positives)
    result["wrong_order_detected"] = bool(negatives) and all(negatives)
    result["input_hashes_after"] = input_hashes()
    result["inputs_unchanged"] = result["input_hashes_before"] == result["input_hashes_after"]
    (output / "summary.json").write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps({"summary": str(output / "summary.json"), "seconds": result["seconds"]}))
    if not all(result[k] for k in ("controls_detected", "pilot_samples_passed", "positive_goals_passed",
                                  "wrong_order_detected", "inputs_unchanged")):
        raise SystemExit(1)


if __name__ == "__main__":
    main()
