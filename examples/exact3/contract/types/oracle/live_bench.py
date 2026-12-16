"""Diagnostic elapsed time and memory, including the complete K consumer probe."""
from pathlib import Path
import shutil
import sys

from expansion_bench import RSS
import live


def bench(ctx):
    ctx.build_reference()
    work = ctx.work
    live.stage(ctx)
    src, *words = Path("oracle/live-vectors.txt").read_text().splitlines()[2].split()
    assert words == ["2", "3", "1", "0", "0"]
    (work / "pattern.source").write_bytes(bytes.fromhex(src))
    (work / "abi").mkdir()
    body = (work / "wasm.lsrk").read_text()
    start = body.index("@export_abi\npub fn ct_live_2(")
    body = body[:body.index("@export_abi")] + body[start:body.index("@export_abi", start + 1)]
    (work / "timed.lsrk").write_text(body)
    print("Compiler", ctx.pin, ctx.sha(Path(ctx.laser)), ctx.run("rustc", "--version", cwd=ctx.rust).strip())
    print("K source", ctx.sha(work / "timed.lsrk"))
    print(ctx.run(ctx.laser, "build", "timed.lsrk", "--release", "--lean",
                  "--static-lib", "libtimed.a", "--emit-abi", "abi").splitlines()[0])
    for file in ("meter.rs", "live_bench.rs"):
        shutil.copy(ctx.root / "oracle" / file, work)
    for trace in (False, True):
        ctx.run("rustc", "--edition=2021", "-O", "-Clto=thin", "-Cpanic=abort", work / "live_bench.rs",
                *ctx.dependencies(), "--extern", ctx.external("contract_syntax"),
                "--extern", ctx.external("contract_types"), "-Lnative=" + str(work), "-lstatic=timed",
                *(["--cfg", "trace"] if trace else []), "-o", work / "pattern", cwd=ctx.rust)
        output = ctx.run("./pattern")
        if trace:
            print(output, end="")
        else:
            ctx.summarize("pattern-receiver", output, 64)
            for arm in range(3):
                rss = ctx.run(sys.executable, "-c", RSS, "./pattern", str(arm)).strip()
                print(f"Peak RSS arm {arm} bytes {int(rss)}")
