"""Measure imported placement and competing bitcode pipelines on macOS Arm64."""
import json
import re
import shutil
import subprocess
import time

VARIANTS = ("copied", "forced", "plain", "split", "joined", "hinted",
            "splitall", "joinedall", "hintedall")


def bitcode(d, name, archive):
    # @ref LLP 0046.022#revised-mechanism — measured control only.
    objects = []
    for module in ("decode", "cache_use"):
        source = d / f"{module}.c"
        if name.startswith("hinted") and module == "decode":
            head = f"uint32_t {name}_decode_inst("
            code = source.read_text()
            if code.count(head) != 2:
                raise ValueError("provider declaration changed")
            source.write_text(code.replace(head, "__attribute__((always_inline)) " + head))
        bc = source.with_suffix(".bc")
        subprocess.run(["clang", "-std=c11", "-O3", "-ffp-contract=off", "-fno-fast-math",
                        "-fno-strict-aliasing", "-Werror=unknown-attributes", "-emit-llvm",
                        "-Xclang", "-disable-llvm-passes", "-c", source, "-o", bc], check=True)
        objects.append(bc)
    if not name.startswith("split"):
        combined = d / "combined.bc"
        subprocess.run(["llvm-link", *objects, "-o", combined], check=True)
        objects = [combined]
    for src in objects:
        subprocess.run(["clang", "-O3", "-ffp-contract=off", "-fno-fast-math",
                        "-c", src, "-o", src.with_suffix(".o")], check=True)
    subprocess.run(["ar", "rcs", archive, *(src.with_suffix(".o") for src in objects)], check=True)


def build(work, here, laser):
    shutil.copy(here / "imports.rs", work)
    for name in VARIANTS:
        d = work / name
        archive = work / f"lib{name}.a"
        copied = name in ("copied", "forced")
        force = name in ("forced", "plain") or name.endswith("all")
        args = [laser, "build", here / "cache_use.lsrk", "--release", "--lean",
                "--symbol-prefix", name + "_", "--emit-abi", d, "--json"]
        if force:
            args.append("--force-all-checks")
        if copied:
            args.extend(["--inline-record", "decode_inst", "--static-lib", d / archive.name])
        elif name == "plain":
            args.extend(["--static-lib", archive])
        start = time.perf_counter_ns()
        report = json.loads(subprocess.check_output(args))
        counts = tuple(report[k] for k in ("lean_approved", "lean_total", "checks_emitted", "checks_elided"))
        if counts != ((38, 74, 51, 0) if force else (38, 74, 36, 15)):
            raise ValueError(f"check decisions changed: {report}")
        if copied:
            extra = (report["copied_checks_emitted"], report["copied_checks_elided"])
            if (report["imported_calls"] != {"cache_use": 1} or report["provider"] != "decode"
                    or report["copied_rom_bytes"] != 512 or extra != ((29, 0) if force else (18, 11))):
                raise ValueError(f"review copy: {report}")
            (d / archive.name).rename(archive)
        elif name != "plain":
            bitcode(d, name, archive)
        symbols = subprocess.check_output(["llvm-nm", "-g", archive], text=True)
        for suffix in ("decode_inst", "cache_use"):
            if symbols.count(f"T _{name}_{suffix}\n") != 1 or "kCopied_" in symbols:
                raise ValueError("public or private linkage changed")
        print("import", name, (time.perf_counter_ns()-start)//1000, "us including nm",
              archive.stat().st_size, "archive bytes", counts, flush=True)


def inspect(data, external):
    for name in VARIANTS:
        symbol = f"_{name}_cache_use"
        listing = subprocess.check_output(["llvm-objdump", "--disassemble-symbols=" + symbol, "-"],
                                          input=data).decode()
        body = listing.split(f"<{symbol}>:\n", 1)[1].split("\n\n")[0]
        calls = []
        for line in body.splitlines():
            if re.search(r"\b(?:bl|blr|br|b)\s+", line):
                if re.search(r"\sb\s+", line) and "<" + symbol + "+" in line:
                    continue
                target = re.search(r"\bbl\s+(0x[0-9a-f]+)\s+<([^>]+)>", line)
                if target is None:
                    raise ValueError(line)
                dest = external.get(int(target[1], 16), target[2])
                if dest != "___stack_chk_fail":
                    calls.append(dest)
        expect = [] if name.startswith(("hinted", "copied", "forced")) else [f"_{name}_decode_inst"]
        print(symbol, 4*len(body.splitlines()), "bytes", len(re.findall(r"\[sp\b", body)),
              "SP references", calls, flush=True)
        if calls != expect:
            raise ValueError(f"review linked transfers for {name}")
