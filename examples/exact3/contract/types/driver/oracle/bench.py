"""Compare the scope implementation in isolation and inside a full check."""
import shutil


def measure(ctx, tree, oracle):
    ctx.build_reference()
    work = ctx.work
    generated = work / "libdriver_ffi.rlib"
    port = work / "libadapted_types.rlib"
    flags = [x for lib in ctx.REFERENCE[1:]
             for x in ("--extern", ctx.external(lib.replace("-", "_")))]
    ctx.run("rustc", "--edition=2021", "--crate-type=rlib", "--crate-name", "adapted_types",
            "-O", "-Ccodegen-units=1", "-Cpanic=abort", "-Cembed-bitcode=yes",
            tree / "contract/types/src/lib.rs", *ctx.dependencies(), *flags,
            "--extern", f"driver_ffi={generated}", "-o", port, cwd=ctx.rust)
    link = ["-Ldependency=" + str(work), "--extern", ctx.external("contract_types"),
            "--extern", f"adapted_types={port}", "--extern", ctx.external("contract_syntax")]
    shutil.copy(oracle / "bench.rs", work / "branch.rs")
    shutil.copy(ctx.root / "oracle/meter.rs", work)
    for name, src, size in (("branch", work / "branch.rs", 1024),
                            ("checker-actions-32", ctx.root / "oracle/checker.rs", 64)):
        for trace in (False, True):
            ctx.run("rustc", "--edition=2021", "-O", "-Clto=thin", "-Cpanic=abort",
                    src, *ctx.dependencies(), *link, *(["--cfg", "trace"] if trace else []),
                    "-o", work / name, cwd=ctx.rust)
            samples = ctx.run("./" + name)
            if trace:
                print(samples, end="")
            else:
                ctx.summarize(name, samples, size)
