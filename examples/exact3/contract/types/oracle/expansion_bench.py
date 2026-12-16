"""Paired measurements for normalized source through the checked view."""
from pathlib import Path
import shutil
import sys

import expand_check

# Each process measures just one implementation. ru_maxrss includes the
# executable and runtime. Rust's allocator cannot see native arena storage.
RSS = """
import resource, subprocess, sys
subprocess.run(sys.argv[1:], check=True)
usage=resource.getrusage(resource.RUSAGE_CHILDREN)
print(usage.ru_maxrss if sys.platform=='darwin' else usage.ru_maxrss*1024)
"""


def bench(ctx):
    ctx.build_reference()
    print("Compiler", ctx.pin, ctx.sha(Path(ctx.laser)), ctx.run("rustc", "--version", cwd=ctx.rust).strip())
    work = ctx.work
    expand_check.stage(ctx, Path("oracle/expansion-vectors.txt").read_text())
    for name, n in (("plain", 0), ("mixed", 2)):
        case, = [row for row in ctx.report["reference"] if row[1:3] == [10, 0]
                 and row[6] == 1 and row[8] == n]
        (work/(name+".source")).write_bytes(bytes.fromhex(case[0]))
        (work/(name+".errors")).write_bytes(bytes.fromhex(case[-1]))
    # Both arms receive a fresh, valid lease. Exclude stale-lease
    # controls that run only in the correctness gate.
    body = Path("oracle/test_expansion.lsrk").read_text()
    body = body[:body.index("  var stale=b")] + body[body.index("  let count=ct_input_ambiguous"):]
    body += """
@export_abi
pub fn ct_compare_expansion(src, expected: Slice[u8], instances, faults: u32, edit scratch: Slice[u64]) -> bool:
  return ct_expansion_case(src:, operation: 10, status: 0, ambiguous: 0, instances_expected: instances, captured: 0, roots: 1, names: 0, faults:, expected:, edit scratch:)
"""
    (work/"timed.lsrk").write_text(body)
    (work/"abi").mkdir()
    print("K source", ctx.sha(work/"timed.lsrk"))
    print(ctx.run(ctx.laser, "build", "timed.lsrk", "--release", "--lean",
                  "--static-lib", "libtimed.a", "--emit-abi", "abi").splitlines()[0])
    for file in ("meter.rs", "expansion_bench.rs"):
        shutil.copy(ctx.root/"oracle"/file, work)
    for trace in (False, True):
        ctx.run("rustc", "--edition=2021", "-O", "-Clto=thin", "-Cpanic=abort", work/"expansion_bench.rs",
                *ctx.dependencies(), "--extern", ctx.external("contract_syntax"),
                "-Lnative="+str(work), "-lstatic=timed", *(["--cfg","trace"] if trace else []),
                "-o", work/"expand", cwd=ctx.rust)
        for i,name in enumerate(("plain", "mixed")):
            output=ctx.run("./expand", str(i))
            if trace:
                print("expansion-"+name)
                print(output, end="")
            else:
                ctx.summarize("expansion-"+name, output, 64)
                for arm in range(3):
                    rss=ctx.run(sys.executable, "-c", RSS, "./expand", str(i), str(arm)).strip()
                    print(f"Peak RSS arm {arm} bytes {int(rss)}")
