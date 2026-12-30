"""Public first-match mutations: proofs, checked-block admission and bounded API witnesses."""
import argparse
import ctypes
import hashlib
import json
import os
from pathlib import Path
import resource
import re
import signal
import shutil
import subprocess as sp
import sys
import tempfile
import time

from variants import generate

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
TOOL = ROOT / "r/laser.py"
OUT = HERE / "mutation_results"
EXPECTED_PROOFS = {"always-end": (1, 0), "return-from": (1, 0), "last-match": (1, 0), "omitted-control": (1, 0),
                   "wrong-start": (1, 1), "overlong-tail": (1, 1), "shared-wrong": (0, 0), "harmless": (0, 0), "bad-block": (0, 0)}
CASES = ("always-end", "return-from", "last-match", "omitted-control", "wrong-start", "overlong-tail", "shared-wrong", "harmless", "bad-block")


def sha(text):
    return hashlib.sha256(text.encode()).hexdigest()


def replace(text, old, new):
    assert text.count(old) == 1, (old, text.count(old))
    return text.replace(old, new)


def body(text, name, new):
    lines, output, copying = text.splitlines(), [], True
    for line in lines:
        if line.startswith("fn ") or line.startswith("fast "):
            if not copying:
                output.extend("\t" + row for row in new.splitlines())
            copying = True
        if line.startswith("fn " + name + "("):
            copying = False
            output.append(line)
        elif not copying and (line.startswith("\tneeds ") or line.startswith("\tgives ")):
            output.append(line)
        elif copying:
            output.append(line)
    if not copying:
        output.extend("\t" + row for row in new.splitlines())
    return "\n".join(output) + "\n"


def weak(text):
    return "\n".join(row for row in text.splitlines() if not row.startswith(("\tgives each ", "\tgives result == text.len or ", "\t\tkeep each "))) + "\n"


def mutate(text, name):
    if name == "always-end":
        return body(text, "find", "return text.len")
    if name == "return-from":
        return body(text, "find", "return 0")
    if name == "last-match":
        return body(text, "find", "var at = text.len\nfor i in 0..<text.len:\n\tkeep at <= text.len\n\tif text[i] == '\"' or text[i] == '\\\\' or text[i] < 32: at = i\nreturn at")
    if name == "omitted-control":
        return replace(text, " or text[i] < 32: return i", ": return i")
    if name == "wrong-start":
        return replace(text, "return from + find(text[from..<text.len])", "return from + find(text[0..<text.len])")
    if name == "overlong-tail":
        return replace(text, "for i in 0..<text.len:", "for i in 0..<text.len + 1:")
    if name == "shared-wrong":
        return (text.replace(" or text[i] < 32: return i", ": return i")
                .replace(" and c >= 32", "").replace(" or text[result] < 32", "")
                .replace(" | v.lt(u8x16(32))", ""))
    if name == "harmless":
        return replace(text, " or text[i] < 32: return i", " or text[i] <= 31: return i")
    if name == "bad-block":
        return replace(text, "v.lt(u8x16(32))", "v.lt(u8x16(31))")
    raise AssertionError(name)


def clean(text, temp):
    if text == sys.executable:
        return "python3"
    return text.replace(str(ROOT) + "/", "").replace(str(temp), "<TRIAL>")



def normalize(value):
    if isinstance(value, str):
        return "python3" if value == sys.executable else value
    if isinstance(value, list):
        return [normalize(x) for x in value]
    if isinstance(value, dict):
        return {k: normalize(v) for k, v in value.items()}
    return value


def command(args, env, temp, timeout=100):
    started = time.perf_counter()
    try:
        job = sp.run(list(map(str, args)), capture_output=True, text=True, env=env, cwd=ROOT, timeout=timeout)
        return {"command": [clean(str(x), temp) for x in args], "exit": job.returncode,
                "wall_seconds": time.perf_counter() - started, "stdout": clean(job.stdout, temp), "stderr": clean(job.stderr, temp)}
    except sp.TimeoutExpired:
        return {"command": [clean(str(x), temp) for x in args], "exit": None, "wall_seconds": time.perf_counter() - started,
                "timeout": timeout, "stdout": "", "stderr": "owned child timed out and was killed/reaped by subprocess.run"}



def validate_proof(name, label, result):
    expected = EXPECTED_PROOFS[name][label == "bounds-only"]
    assert result["exit"] == expected, (name, label, expected, result)
    output = (result["stdout"] + result["stderr"]).lower()
    assert not any(marker in output for marker in ("no answer", "not known yet", "timed out", "out of time")), (name, label, result)
    if expected:
        diagnostic = "there is no such element" if name == "overlong-tail" else "this is not kept" if name == "omitted-control" else "this is not what it gives"
        assert "checks may fail" in output and diagnostic in output, (name, label, result)
    else:
        assert "3 of 3 functions fail no check" in output, (name, label, result)
    result["expected_exit"] = expected
    result["verdict"] = "shown" if not expected else "open obligations, no timeout credited"
    return result


def worker(library, case):
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
    lib = ctypes.CDLL(library)
    text, start = bytes.fromhex(case["hex"]), case.get("start", 0)
    data = (ctypes.c_uint8 * max(1, len(text)))(*text)
    if case["api"] == "probe":
        fn = lib.probe
        fn.argtypes = [ctypes.POINTER(ctypes.c_uint8), ctypes.c_size_t, ctypes.c_uint32]
        fn.restype = ctypes.c_uint32
        print(json.dumps({"index": fn(data, len(text), start), "unchanged": bytes(data)[:len(text)] == text}))
        return
    def box():
        raw = ctypes.create_string_buffer(272)
        return raw, ctypes.c_void_p((ctypes.addressof(raw) + 15) & -16)
    raw_doc, doc = box()
    raw_out, out = box()
    lib.json_parse.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_uint8), ctypes.c_size_t]
    lib.json_parse.restype = ctypes.c_uint32
    lib.json_root.argtypes, lib.json_root.restype = [ctypes.c_void_p], ctypes.c_uint32
    lib.json_kind.argtypes, lib.json_kind.restype = [ctypes.c_void_p, ctypes.c_uint32], ctypes.c_uint32
    lib.json_write.argtypes, lib.json_write.restype = [ctypes.c_void_p, ctypes.c_uint32, ctypes.c_void_p], ctypes.c_uint32
    lib.json_copy.argtypes, lib.json_copy.restype = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_size_t], ctypes.c_uint32
    lib.json_end.argtypes, lib.json_end_out.argtypes = [ctypes.c_void_p], [ctypes.c_void_p]
    result = {"parse_code": lib.json_parse(doc, data, len(text))}
    if result["parse_code"] == 0:
        root = lib.json_root(doc)
        result["kind"] = lib.json_kind(doc, root)
        n = lib.json_write(doc, root, out)
        dest = ctypes.create_string_buffer(n + 1)
        copied = lib.json_copy(out, dest, n)
        result["written_hex"] = dest.raw[:copied].hex()
    lib.json_end(doc)
    lib.json_end_out(out)
    result["unchanged"] = bytes(data)[:len(text)] == text
    result["cleanup_zero"] = ctypes.string_at(doc, 256) == bytes(256) and ctypes.string_at(out, 256) == bytes(256)
    print(json.dumps(result))


def reference(text):
    try:
        value = json.loads(text.decode("utf-8"), parse_constant=lambda x: (_ for _ in ()).throw(ValueError(x)))
        return {"accepted": True, "value": value}
    except (ValueError, UnicodeError):
        return {"accepted": False}


def replay(library, case, env, temp):
    result = command([sys.executable, "-B", __file__, "--worker", library, "--case", json.dumps(case, separators=(",", ":"))], env, temp, 4)
    result.pop("command")
    if result["exit"] == 0:
        result["observed"] = json.loads(result["stdout"])
    text = bytes.fromhex(case["hex"])
    result["expected"] = ({"index": next((i for i in range(case.get("start", 0), len(text)) if text[i] < 32 or text[i] in (34, 92)), len(text))}
                          if case["api"] == "probe" else reference(text))
    return result


def failure(case, result):
    if result["exit"] != 0:
        if result["exit"] is None:
            return "incomplete-timeout"
        if result["exit"] == -signal.SIGABRT:
            if re.search(r"^stopped: there is no such element, scanner\.lsr:\d+$", result.get("stderr", "").strip()):
                return "checked-index-stop"
            if result.get("stderr", "").startswith("stopped:"):
                return "checked-runtime-stop"
        raise RuntimeError("replay harness or unclassified native failure: " + str(result))
    seen, expected = result["observed"], result["expected"]
    if not seen["unchanged"] or not seen.get("cleanup_zero", True):
        return "mutation-or-cleanup"
    if case["api"] == "probe":
        return "wrong-index" if seen["index"] != expected["index"] else None
    accepted = seen["parse_code"] == 0
    if accepted != expected["accepted"]:
        return "wrong-acceptance"
    if accepted:
        written = reference(bytes.fromhex(seen["written_hex"]))
        if not written["accepted"] or written["value"] != expected["value"]:
            return "wrong-decoded-value"
    return None


def minimize(library, case, result, env, temp):
    target, original_acceptance = failure(case, result), result["expected"].get("accepted")
    initial = {"case": dict(case), "result": result, "failure": target}
    checks, text = 0, bytes.fromhex(case["hex"])
    if target is None or target == "incomplete-timeout":
        return {"initial": initial, "case": case, "result": result, "failure": target, "deletion_checks": 0}
    changed = True
    while changed:
        changed = False
        for at in range(len(text)):
            shorter = text[:at] + text[at + 1:]
            if case["api"] == "probe" and case.get("start", 0) > len(shorter):
                continue
            if case["api"] != "probe" and reference(shorter)["accepted"] != original_acceptance:
                continue
            trial = {**case, "hex": shorter.hex()}
            observed = replay(library, trial, env, temp)
            checks += 1
            if failure(trial, observed) == target:
                case, text, result, changed = trial, shorter, observed, True
                break
    return {"initial": initial, "case": case, "result": result, "failure": target, "deletion_checks": checks,
            "minimality": "single-byte-deletion minimal, fixed start and failure class; parser reference acceptance preserved"}



def tail_evidence(item):
    if item is None:
        return {"confirmed": False, "status": "not-selected"}
    if item.get("build", {}).get("exit") != 0:
        return {"confirmed": False, "status": "build-not-successful"}
    if item.get("tail_replay_guard") != "source_checked_index_access_confirmed":
        return {"confirmed": False, "status": "index-guard-not-established"}
    expected = item["expected_index_diagnostic"]
    witnesses = item.get("witnesses", [])
    if {w["case"]["api"] for w in witnesses} != {"probe", "json_parse"}:
        return {"confirmed": False, "status": "public-replays-incomplete"}
    for witness in witnesses:
        for result in (witness["initial"]["result"], witness["result"]):
            if result.get("exit") != -signal.SIGABRT or result.get("stderr", "").strip() != expected:
                return {"confirmed": False, "status": "target-index-diagnostic-not-replayed"}
    return {"confirmed": True, "status": "specific-checked-index-trap-replayed", "diagnostic": expected}


def classifier_controls(actual):
    controls = {"omitted_tail": tail_evidence(None)}
    assert not controls["omitted_tail"]["confirmed"]
    if actual is not None:
        failed = json.loads(json.dumps(actual))
        failed["build"]["exit"] = 2
        controls["failed_build"] = tail_evidence(failed)
        unrelated = json.loads(json.dumps(actual))
        for witness in unrelated["witnesses"][:1]:
            for result in (witness["initial"]["result"], witness["result"]):
                result["exit"] = -signal.SIGABRT
                result["stderr"] = "stopped: the assert is false, scanner.lsr:8\n"
        controls["unrelated_checked_stop"] = tail_evidence(unrelated)
        assert not controls["failed_build"]["confirmed"] and not controls["unrelated_checked_stop"]["confirmed"]
    return {"scope": "synthetic result-classifier controls, never native mutation evidence", "controls": controls}


def main(names):
    OUT.mkdir(exist_ok=True)
    existing = normalize(json.loads((OUT / "results.json").read_text())) if (OUT / "results.json").exists() else {}
    report = {"harness_validation": "Worker invocation failures are harness errors, never program defects. An initial argparse-only provisional run was invalidated and replaced; it supplies no replay evidence.", "revision": sp.run(["git", "rev-parse", "HEAD"], cwd=ROOT, capture_output=True, text=True).stdout.strip(),
              "scanner_sha256": sha((HERE / "scanner.lsr").read_text()), "variants_sha256": sha((HERE / "variants.py").read_text()), "run_selection": list(names), "cases": []}
    if existing.get("scanner_sha256") == report["scanner_sha256"] and existing.get("variants_sha256") == report["variants_sha256"]:
        report["cases"] = [c for c in existing.get("cases", []) if c["name"] not in names]
    with tempfile.TemporaryDirectory(prefix="laser-pay-mutations-") as d:
        temp = Path(d)
        for name in names:
            folder = temp / name
            blocked = name in ("shared-wrong", "harmless", "bad-block")
            entry = generate(folder, "checked16" if blocked else "scalar")
            scanner = folder / "scanner.lsr"
            code = mutate(scanner.read_text(), name)
            scanner.write_text(code)
            item = {"name": name, "source_sha256": sha(code), "has_checked16": blocked, "proofs": [], "witnesses": []}
            (OUT / (name + ".scanner.lsr")).write_text(code)
            env = dict(os.environ)
            env.pop("LASER_TURNS", None)
            item["build_mode"] = "ordinary build; no --whole or LASER_TURNS override"
            item["cache_phases"] = "fresh distinct strong, bounds-only and build directories"
            for label, checked in (("strong", code), ("bounds-only", weak(code))):
                scanner.write_text(checked)
                phase_env = {**env, "LASER_CACHE": str(folder / ("cache-" + label))}
                result = command([sys.executable, "-B", TOOL, "stops", scanner, "--seconds", "2", "--jobs", "1"], phase_env, temp)
                validate_proof(name, label, result)
                result["contract"] = label
                item["proofs"].append(result)
            scanner.write_text(code)
            env["LASER_CACHE"] = str(folder / "cache-build")
            library = folder / "reader.dylib"
            item["build"] = command([sys.executable, "-B", TOOL, "build", entry, "-o", library], env, temp, 150)
            if item["build"]["exit"] == 0:
                emitted = folder / "reader.c"
                item["build_source"] = command([sys.executable, "-B", TOOL, "build", entry, "-o", emitted], env, temp)
                assert item["build_source"]["exit"] == 0, item["build_source"]
                generated = emitted.read_text()
                item["emitted_c_sha256"] = hashlib.sha256(generated.encode()).hexdigest()
                if blocked:
                    accepted = "loop_find(" in generated
                    item["checked_block"] = {"checker_produced_loop_find": accepted,
                                               "fallback_diagnostic": item["build"]["stderr"],
                                               "scope": "checked generated C selection; optimized executable audit belongs to the separate parent trial"}
                    assert accepted == (name != "bad-block"), item["checked_block"]
                if name == "overlong-tail":
                    assert re.search(r"p_text\.p\[wix\(l\d+_i, p_text\.len", generated), "scanner loop index guard missing"
                    item["tail_replay_guard"] = "source_checked_index_access_confirmed"
                    at = next(i for i, row in enumerate(code.splitlines(), 1) if "if text[i]" in row)
                    item["expected_index_diagnostic"] = f"stopped: there is no such element, scanner.lsr:{at}"
                probes = {"always-end": (b'"A"', 1), "return-from": (b"A", 0), "last-match": (b'\\n"', 0),
                          "omitted-control": (b"\x1f", 0), "wrong-start": (b"A", 1), "overlong-tail": (b"", 0),
                          "shared-wrong": (b"A" * 16 + b"\x1f" + b"A" * 16, 0), "harmless": (b"A" * 32 + b'\\n"', 0), "bad-block": (b"A" * 16 + b"\x1f" + b"A" * 16, 0)}
                parsers = {"always-end": b'"A"', "return-from": b'"A"', "last-match": b'"\\n"',
                           "omitted-control": b'"\x1f"', "wrong-start": b'"A"', "overlong-tail": b'"',
                           "shared-wrong": b'"' + b"A" * 16 + b"\x1f" + b"A" * 16 + b'"', "harmless": b'"' + b"A" * 32 + b'\\nB"', "bad-block": b'"' + b"A" * 16 + b"\x1f" + b"A" * 16 + b'"'}
                text, start = probes[name]
                for case in ({"api": "probe", "hex": text.hex(), "start": start}, {"api": "json_parse", "hex": parsers[name].hex()}):
                    observed = replay(library, case, env, temp)
                    item["witnesses"].append(minimize(library, case, observed, env, temp))
                if name in ("harmless", "bad-block"):
                    assert all(w["failure"] is None for w in item["witnesses"]), item
                else:
                    assert any(w["failure"] in ("wrong-index", "wrong-acceptance", "wrong-decoded-value", "mutation-or-cleanup", "checked-runtime-stop", "checked-index-stop") for w in item["witnesses"]), item
            if name == "overlong-tail":
                item["tail_evidence"] = tail_evidence(item)
                if item["build"]["exit"] == 0:
                    assert item["tail_evidence"]["confirmed"], item["tail_evidence"]
            report["cases"].append(item)
            (OUT / "results.json").write_text(json.dumps(report, indent=2) + "\n")
            print(name, "proofs", [r["exit"] for r in item["proofs"]], "build", item["build"]["exit"],
                  "replay", [(w["case"]["api"], w["failure"]) for w in item["witnesses"]], flush=True)
    report["cases"].sort(key=lambda c: CASES.index(c["name"]))
    tail = next((c for c in report["cases"] if c["name"] == "overlong-tail"), None)
    report["tail_evidence"] = tail_evidence(tail if "overlong-tail" in names else None)
    report["classifier_controls"] = classifier_controls(tail)
    report["tool_receipt"] = "one/pay/proof.native.json"
    report["generator_sha256"] = hashlib.sha256(Path(__file__).read_bytes()).hexdigest()
    report["boundary"] = "Disposable generated public readers only; no original reader edits. Proof results are modular, with existing compiler/CBMC trust. Bounds-only controls remove functional postconditions and functional loop annotations; executable bodies and ordinary guards are unchanged. Native replays run in bounded subprocesses with core files disabled and ordinary Laser runtime guards intact; a target-specific checked index trap is claimed only when tail_evidence.confirmed is true (successful build, emitted index guard and both public replay diagnostics). Omitted cases, failed builds, timeouts and unrelated stops establish no such claim. No guard-page/ASan or optimized-machine-code guarantee is claimed here. Python reference is used on these explicit small string inputs only. Shared-wrong intentionally changes both code and its specification/block; closure is not evidence of the intended JSON semantics. Block build diagnostics and actual public fallback behavior are recorded separately."
    (OUT / "results.json").write_text(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("names", nargs="*")
    parser.add_argument("--worker")
    parser.add_argument("--case")
    args = parser.parse_args()
    if args.worker:
        worker(args.worker, json.loads(args.case))
    else:
        if set(args.names) - set(CASES):
            parser.error("unknown mutation name")
        main(args.names or CASES)
