"""Inspect and compare the Arm64 ASCII kernels on two Ibex apps."""
import argparse
import hashlib
import json
import platform
import re
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
DIRECT = HERE.parents[1] / "direct"
LASER = HERE.parents[2] / "target/release/laser"


def engine(root):
    raw = subprocess.check_output(["cargo", "+1.99.1", "build", "--offline", "--release",
                                   "--locked", "-p", "ibex-compiler-cli", "--message-format=json"],
                                  cwd=root, text=True)
    result = {}
    for entry in map(json.loads, raw.splitlines()):
        name = entry.get("target", {}).get("name")
        if name in ("ibex_vm", "ibex_bc", "ibex_aot", "ibex3c") and entry["profile"]["opt_level"] == "3":
            if name == "ibex_vm":
                result["hybrid"] = "laser-vm-simd" in entry["features"]
            if name in result:
                raise ValueError(f"check default feature selection for {name}")
            result[name] = Path(entry["filenames"][0])
    if result["hybrid"] != ("laser-vm-simd" in (root/"crates/ibex-vm/Cargo.toml").read_text()):
        raise ValueError("expected the pinned default scanner")
    print("engine", "hybrid" if result["hybrid"] else "rust", flush=True)
    return result


# @ref LLP 0046.025#revision — fix the whole source and choose
# the large body and the tail independently.
CHOICES = {"scalar": [], "small": ["high16"], "wide": ["high64"], "direct": ["high16", "high64"]}


def build_choices(work, direct):
    src = work / "windows.lsrk"
    text = direct.replace("  facets no_gc, fuel", "  facets no_gc, fuel\n  certify no_alloc")
    if text.count("certify no_alloc") != 1:
        raise ValueError("review allocation request")
    src.write_text(text)
    print("scanner choices", flush=True)
    checked = None
    for name, functions in CHOICES.items():
        d = work / name
        lib = f"lib{name}.a"
        args = [LASER, "build", src, "--release", "--symbol-prefix", name + "_",
                "--emit-abi", d, "--static-lib", d/lib, "--json",
                "--prove-asm" if functions else "--portable-blocks"]
        if len(functions) == 1:
            args += ["--asm-only", functions[0]]
        report = json.loads(subprocess.check_output(args))
        facts = tuple(report[k + "_blake3"] for k in ("source", "ir", "witness", "mask"))
        if checked is None:
            checked = facts
        asm = report["assembly"]
        sites = sum(2 if k == "high16" else 8 for k in functions)
        if (facts != checked or asm["portable"] != [k for k in CHOICES["direct"] if k not in functions]
                or [s["function"] for s in asm["selections"]] != functions
                or report["prefix_guards"] != len(functions) or report["displaced_prefix_sites"] != sites
                or json.loads((d/"selection.json").read_text()) != report):
            raise ValueError("scanner proof or selection changed")
        emitted, elided = report["checks_emitted"], report["checks_elided"]
        print("choice", name, "guards", len(functions), "displaced", sites, "kept", emitted,
              "omitted", elided, report["elapsed_ms"], "ms incl", report["proof_ms"], "proof ms",
              sum(f.stat().st_size for f in d.iterdir()), "bytes", *facts, flush=True)
        (d/lib).rename(work/lib)
        (d/"windows.rs").rename(work/f"{name}.rs")
        yield name


def build(work, checked_words, choices):
    vector = (DIRECT / "ascii.lsrk").read_text()
    direct = (DIRECT / "windows.lsrk").read_text()
    narrow = direct[:direct.index("fn high64")] + direct[direct.index("@export_abi"):]
    narrow = narrow[:narrow.index("    if data.len>=64:")] + narrow[narrow.index("    let end="):]
    bad = direct.replace("v4.16b, v0.16b, v3.16b", "v4.16b, v0.16b, v0.16b")
    if bad == direct:
        raise ValueError("negative mutation no longer applies")
    if choices:
        yield from build_choices(work, direct)
    for name, body, flag in [
            ("portable", vector, "--lean"), ("checked", vector, "--force-all-checks"),
            ("scalar", direct, "--force-all-checks"), ("narrow", narrow, "--asm"),
            ("direct", direct, "--asm"), ("replay", direct, "--check-asm"),
            ("bad", bad, "--check-asm")]:
        if choices and name in CHOICES:
            continue
        src = work / f"{name}.lsrk"
        # @ref LLP 0046.023#revision — keep the same reference and certificate.
        if (checked_words or choices) and name in ("direct", "narrow", "scalar"):
            body = body.replace("  facets no_gc, fuel", "  facets no_gc, fuel\n  certify no_alloc")
            if body.count("certify no_alloc") != 1:
                raise ValueError("review scanner allocation request")
            flag = "--lean" if name == "scalar" else "--prove-asm"
        src.write_text(body)
        archive = work / f"lib{name}.a"
        d = work / name if flag == "--prove-asm" else work
        start = time.perf_counter_ns()
        report = json.loads(subprocess.check_output([
            LASER, "build", src, "--release", flag, "--symbol-prefix", name + "_",
            "--static-lib", d / archive.name, "--emit-abi", d, "--json"]))
        if flag == "--prove-asm":
            sel = report["assembly"]
            expected = ["high16"] if name == "narrow" else ["high16", "high64"]
            if (sel["mode"] != "model_equivalence" or report["prefix_guards"] != len(expected)
                    or [s["function"] for s in sel["selections"]] != expected
                    or report["linked_verified"] or report["caller_verified"]):
                raise ValueError("unexpected scanner model evidence")
            (d / archive.name).rename(archive)
            (d / f"{name}.rs").rename(work / f"{name}.rs")
            print("proof", name, report["proof_ms"], report["lean_ir"], flush=True)
        elif name == "portable":
            if (report["checks_emitted"] or report["verification_mode"] != "lean4"
                    or report["lean_total"] != report["lean_approved"] or not report["lean_total"]):
                raise ValueError("missing portable verification")
        elif report["checks_elided"] and not (checked_words and name == "scalar"):
            raise ValueError(f"unexpected removal of checks for {name}")
        if flag in ("--asm", "--check-asm"):
            selection = report["assembly"]
            expected = ["high16"] if name == "narrow" else ["high16", "high64"]
            if (sorted(selection["functions"]) != expected or
                    selection["mode"] != ("trusted" if flag == "--asm" else "differential")):
                raise ValueError(f"wrong selection for {name}")
        print("build", name, (time.perf_counter_ns()-start)//1000, "us", archive.stat().st_size,
              "bytes", report["checks_emitted"], "checks", flush=True)
        yield name


def inspect(exe, names, hybrid, choices):
    labels = {f"_{n}_scan" for n in names}
    if hybrid:
        labels.add("_ibex_vm_simd_is_ascii_simd")
    text = subprocess.check_output(["llvm-objdump", "--disassemble-symbols=" + ",".join(labels),
                                    exe], text=True)
    parts = re.findall(r"^[0-9a-f]+ <(_\w+)>:\n((?:[0-9a-f]+:.*\n)+)", text, re.M)
    if len(parts) != len(labels) or set(dict(parts)) != labels:
        raise ValueError("expected one linked symbol per scanner")
    if hybrid:
        bodies = {key: [row.split()[1] for row in s.splitlines()] for key, s in parts}
        print("same linked words", bodies["_portable_scan"] == bodies["_ibex_vm_simd_is_ascii_simd"])
    for label, listing in parts:
        words = [s.split()[1] for s in listing.splitlines()]
        calls = len(re.findall(r"\b(?:blr|bl|br)\b", listing))
        module = label[1:-5]
        if module in ("direct", "replay", "narrow", "bad", "small", "wide"):
            selected = CHOICES.get(module) if choices else None
            source = (exe.parent / ("windows.lsrk" if selected else f"{module}.lsrk")).read_text()
            seen = []
            function = None
            for line in source.splitlines():
                if line.startswith("fn "):
                    function = line[3:].split("(")[0]
                if selected and function not in selected:
                    continue
                if "unsafe asm" not in line:
                    continue
                seen.append(function)
                ops = re.findall(r'"([^"]+)"', line)
                raw = subprocess.check_output(["llvm-mc", "-triple=aarch64", "-show-encoding"],
                                              input="\n".join(ops)+"\n", text=True)
                seq = [bytes(int(x, 16) for x in enc.split(","))[::-1].hex()
                       for enc in re.findall(r"encoding: \[([^]]+)\]", raw)]
                hits = sum(words[i:i+len(seq)] == seq for i in range(len(words)))
                if len(seq) != len(ops) or not seq or not hits or calls:
                    raise ValueError(f"missing inline sequence in {label}, {hits} hits {calls} calls")
            if selected and seen != selected:
                raise ValueError(f"missing function in {label}")
        print("site", label, len(words)*4, "bytes", calls, "calls", flush=True)
    print("linked scan", hashlib.sha256(exe.read_bytes()).hexdigest(), flush=True)


def run(args, work):
    root = args.ibex.resolve()
    libs = engine(root)
    apps = []
    for name in ("mini-react-runtime", "sloppy-react-dashboard"):
        output = work / f"{name}.ibc"
        subprocess.run([libs["ibex3c"], root/f"bench/apps/{name}.tsx", "-o", output], check=True)
        apps.append(output)
    names = list(build(work, args.selection, args.choices))
    if args.reverse:
        names.reverse()
    for f in ("scan.rs", "pairs.rs"):
        shutil.copyfile(HERE / f, work / f)
    exe = work / "scanner"
    cmd = ["rustc", "+1.99.1", "--edition=2024", "-O", "-C", "lto=fat", "-C", "panic=abort",
           "-C", "codegen-units=1", "-L", f"dependency={libs['ibex_vm'].parent}", "-L", "."]
    if args.choices:
        cmd += ["--cfg", "choices"]
    if libs["hybrid"]:
        cmd += ["--cfg", "hybrid"]
    for key in ("ibex_vm", "ibex_bc"):
        cmd += ["--extern", f"{key}={libs[key]}"]
    for n in names:
        cmd += ["-l", "static=" + n]
    cmd += ["scan.rs", "-o", exe]
    subprocess.run(cmd, cwd=work, check=True)
    inspect(exe, names, libs["hybrid"], args.choices)
    if args.prove:
        # @ref LLP 0046.019#revision — bind model evidence to these
        # linked occurrences before executing the scanner.
        for name in ("direct", "replay"):
            subprocess.run([sys.executable, "-B", DIRECT / "prove.py", work / f"{name}.lsrk",
                            "high16", "high64", "--exe", exe, "--symbol", f"_{name}_scan"],
                           check=True)
        subprocess.run([sys.executable, "-B", DIRECT / "prove.py", work / "bad.lsrk",
                        "high64", "--exe", exe, "--symbol", "_bad_scan", "--witness",
                        *(["0"] * 7), "0x8000000000000000"], check=True)
    subprocess.run([exe, "check", *apps], check=True)
    if args.bench:
        for i in range(9):
            subprocess.run([exe, str(i), *apps], check=True)
        subprocess.run(cmd + ["--cfg", 'feature="memory"'], cwd=work, check=True)
        inspect(exe, names, libs["hybrid"], args.choices)
        subprocess.run([exe, "memory", *apps], check=True)


if __name__ == "__main__":
    if platform.system() != "Darwin" or platform.machine() != "arm64":
        raise SystemExit("requires Darwin Arm64 and LLVM tools")
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("ibex", type=Path)
    p.add_argument("--bench", action="store_true")
    checks = p.add_mutually_exclusive_group()
    checks.add_argument("--prove", action="store_true")
    checks.add_argument("--selection", action="store_true")
    checks.add_argument("--choices", action="store_true")
    p.add_argument("--reverse", action="store_true")
    with tempfile.TemporaryDirectory(prefix="laser-scan-") as wd:
        run(p.parse_args(), Path(wd))
