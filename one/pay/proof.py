"""Scalar first-match proof receipt, opaque-contract controls and native regression corpus."""
import ctypes
import hashlib
import itertools
import json
import os
import platform
import re
import shutil
import subprocess as sp
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
TOOL = ROOT / "r/laser.py"
SCANNER = HERE / "scanner.lsr"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def public(text, env):
    if text == sys.executable:
        return "python3"
    text = text.replace(str(ROOT) + "/", "")
    parent = Path(env["LASER_CACHE"])
    while parent.parent != parent and not parent.name.startswith("laser-pay-proof-"):
        parent = parent.parent
    if parent.name.startswith("laser-pay-proof-"):
        text = text.replace(str(parent), "<TRIAL>")
    return text


def run(args, env, timeout=90):
    start = time.perf_counter()
    result = sp.run(list(map(str, args)), capture_output=True, text=True, env=env, cwd=ROOT, timeout=timeout)
    return {"command": [public(str(x), env) for x in args], "exit": result.returncode, "wall_seconds": time.perf_counter() - start,
            "stdout": public(result.stdout.rstrip(), env), "stderr": public(result.stderr.rstrip(), env)}


def bounds_only(text, function):
    lines, inside = [], False
    for line in text.splitlines():
        if line.startswith("fn "):
            inside = line.startswith("fn " + function + "(")
        if inside and (line.startswith("\tgives each ") or line.startswith("\tgives result == text.len or ")):
            continue
        lines.append(line)
    return "\n".join(lines) + "\n"


def c_body(text, name):
    match = re.search(r"^static u32 f_" + name + r"\([^\n]*\) \{", text, re.M)
    assert match, name
    start, depth = match.end() - 1, 0
    for end in range(start, len(text)):
        depth += (text[end] == "{") - (text[end] == "}")
        if not depth:
            return text[start:end + 1]
    raise AssertionError(name)


def native_cases(library):
    fn = ctypes.CDLL(str(library)).proof_scan
    fn.argtypes = [ctypes.POINTER(ctypes.c_uint8), ctypes.c_size_t, ctypes.c_uint32]
    fn.restype = ctypes.c_uint32
    count, corpus = 0, hashlib.sha256()
    def check(text, start):
        nonlocal count
        buffer = (ctypes.c_uint8 * max(1, len(text)))(*text)
        before = bytes(buffer)
        expected = next((i for i in range(start, len(text)) if text[i] < 32 or text[i] in (34, 92)), len(text))
        found = fn(buffer, len(text), start)
        assert found == expected and bytes(buffer) == before, (text.hex(), start, expected, found)
        count += 1
        corpus.update(len(text).to_bytes(4, "little") + text + start.to_bytes(4, "little") + found.to_bytes(4, "little"))
    alphabet = (0, 31, 32, 33, 34, 35, 91, 92, 93, 127, 128, 255)
    for n in range(5):
        for row in itertools.product(alphabet, repeat=n):
            text = bytes(row)
            for start in range(n + 2):
                check(text, start)
    for b in range(256):
        for start in range(3):
            check(bytes([b]), start)
    for n in (15, 16, 17, 31, 32, 33, 63, 64, 65, 255, 256, 257, 4096):
        for start in (0, 1, n, n + 1):
            check(b"A" * n, start)
        for at in sorted({i for i in (0, 1, 15, 16, 17, 31, 32, 33, n - 1) if i < n}):
            for stop in (0, 1, 31, 34, 92):
                text = bytearray(b"A" * n)
                text[at] = stop
                if at + 1 < n:
                    text[-1] = 34
                for start in sorted({0, 1, at, at + 1, n, n + 1}):
                    check(bytes(text), start)
    return {"calls": count, "corpus_sha256": corpus.hexdigest(), "exhaustive_alphabet": list(alphabet),
            "exhaustive_lengths": [0, 4], "all_single_bytes": True, "longest_slice": 4096,
            "readonly_checked": True, "invalid_start_policy": "return length, outside proof proposition"}


def main():
    sources = [SCANNER, HERE / "proof_consumer.lsr", HERE / "proof_harness.lsr", Path(__file__)]
    receipt = {"revision": sp.run(["git", "rev-parse", "HEAD"], cwd=ROOT, capture_output=True, text=True).stdout.strip(),
               "python": platform.python_version(), "system": platform.platform(),
               "sources": {str(p.relative_to(ROOT)): digest(p) for p in sources}, "runs": []}
    sys.path.insert(0, str(ROOT / "r"))
    import laser
    assert laser.CBMC is not None, "the CLI has no CBMC selected"
    receipt["cbmc_selection"] = "laser.CBMC"
    receipt["cbmc"] = sp.run([laser.CBMC, "--version"], capture_output=True, text=True).stdout.strip()
    receipt["clang"] = sp.run(["clang", "--version"], capture_output=True, text=True).stdout.splitlines()[0]
    strong = SCANNER.read_text()
    with tempfile.TemporaryDirectory(prefix="laser-pay-proof-") as d:
        temporary = Path(d)
        for name, entry, code, want in (
            ("scalar", "scanner.lsr", strong, 0),
            ("consumer-cold", "proof_consumer.lsr", strong, 0),
            ("weak-segment", "proof_consumer.lsr", bounds_only(strong, "segment"), 1),
            ("weak-wrapper", "scanner.lsr", bounds_only(strong, "plain_end"), 1),
        ):
            folder = temporary / name
            folder.mkdir()
            (folder / "scanner.lsr").write_text(code)
            shutil.copyfile(HERE / "proof_consumer.lsr", folder / "proof_consumer.lsr")
            env = {**os.environ, "LASER_CACHE": str(folder / "cache")}
            args = [sys.executable, "-B", TOOL, "stops", folder / entry, "--seconds", "3", "--jobs", "1", "--keep", folder / "questions"]
            result = run(args, env)
            result["name"] = name
            result["scanner_sha256"] = hashlib.sha256(code.encode()).hexdigest()
            result["question_sha256"] = {p.name: digest(p) for p in (folder / "questions").glob("*.c")}
            receipt["runs"].append(result)
            assert result["exit"] == want, result
            if name == "weak-segment":
                for line in (8, 9):
                    assert f"proof_consumer.lsr:{line}: the assert is false" in result["stdout"], result
            if name == "weak-wrapper":
                assert result["stdout"].count("this is not what it gives") == 2 and "segment" in result["stdout"], result
            print(name, result["exit"], result["stdout"].strip(), flush=True)
        env = {**os.environ, "LASER_CACHE": str(temporary / "native-cache"), "LASER_TURNS": "1"}
        library = temporary / "scalar.dylib"
        for suffix, target in (("c", temporary / "scalar.ship.c"), ("h", temporary / "scalar.ship.h"), ("library", library)):
            result = run([sys.executable, "-B", TOOL, "build", HERE / "proof_harness.lsr", "-o", target], env)
            result["name"] = "build-" + suffix
            receipt["runs"].append(result)
            assert result["exit"] == 0, result
            result["artifact_sha256"] = digest(target)
        preprocessed = run(["clang", "-E", "-P", temporary / "scalar.ship.c"], env)
        assert preprocessed["exit"] == 0, preprocessed
        bodies = {name: c_body(preprocessed["stdout"], name) for name in ("segment", "plain_end", "find")}
        assert all("for (" not in bodies[name] and "goto " not in bodies[name] for name in ("segment", "plain_end")), bodies
        assert "stops(" in bodies["plain_end"] and "add_u32(" in bodies["plain_end"] and "wix(" in bodies["find"]
        receipt["shipping_audit"] = {"preprocessed_sha256": hashlib.sha256(preprocessed["stdout"].encode()).hexdigest(), "forced_scalar": "LASER_TURNS=1", "bodies": bodies,
                                      "contract_traversal_in_wrapper_or_segment": False,
                                      "suffix_bounds_addition_and_load_guards_present": True}
        receipt["native_regression"] = native_cases(library)
    receipt["regeneration"] = "python3 -B one/pay/proof.py; <TRIAL> denotes a disposable directory generated by this source. C questions and build artifacts are hashed before deletion, not retained."
    receipt["boundary"] = "Native modular Laser/CBMC induction, not finite enumeration: valid readable immutable byte slices of admitted length <= 2147483647, and start <= length. The scalar and all promises in this chain are checked; opaque callers still rely on callee contracts and the compiler/proof-model/CBMC implementation. No Lean theorem, compiler refinement, fast-block proof or complete JSON caller proof is claimed. Weak controls change promises only, not valid executable bodies; their open assertions are not replayed program defects. Shipping source guards are retained; an optimizing C compiler may remove guards it independently proves redundant."
    (HERE / "proof.native.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print("native scalar corpus:", receipt["native_regression"], flush=True)


if __name__ == "__main__":
    main()
