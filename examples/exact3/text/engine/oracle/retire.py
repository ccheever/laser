"""Bind work-list retirement to the published layout graph."""
from assemble import scratch, here
import os
import json


implementation = here / "core/retire.lsrk"


def source():
    root = here / "vendor/layout"
    # Link the real FIFO and iterator operations without the unrelated
    # fragment payload constructors and unit conversion layer.
    layout = (root / "shared.lsrk").read_text()
    lifetime = (root / "graph/lifetime.lsrk").read_text()
    drain = (root / "graph/drain.lsrk").read_text()
    unit = "\n".join((
        layout[layout.index("record LaOptionalId:"):layout.index("record LaOptionalRevision:")],
        lifetime[:lifetime.index("fn la_fragment_arena_default(")],
        lifetime[lifetime.index("fn la_graph_room("):lifetime.index("@export_abi\npub fn la_graph_grow_queue(")],
        lifetime[lifetime.index("fn la_graph_append("):lifetime.index("fn la_fragment_arena_release(")],
        drain[:drain.index("fn la_fragment_arena_release_lines(")],
        drain[drain.index("fn la_graph_complete("):drain.index("record LaGraphDrain:")],
    ))
    unit += "\n" + implementation.read_text()
    (scratch / "retire.lsrk").write_text(unit)
    return unit


def build(run):
    source()
    result = {}
    for target in ("native64", "wasm32"):
        out = json.loads(run(os.environ["LASER"], "verify", "retire.lsrk", "--lean", "--target="+target, "--json"))
        assert out["ok"] and out["lean_certify_ok"] and out["counterexamples"] == 0
        n = out["lean_approved_sites"]
        result[target] = dict(approved=n, residual=out["lean_total_sites"]-n)
        flags = ["--emit-abi", "retire"] if target == "native64" else ["-o", "retire.wasm"]
        run(os.environ["LASER"], "build", "retire.lsrk", "--release", "--lean", "--target="+target, *flags)
    return result


def replay(literal, count):
    import parts
    # Share the page transition and charging code with the native owner.
    pages = parts.source().split("// A page holds row IDs")[0]
    data = literal((scratch / "retirements.bin").read_bytes())
    return (source() + "\n" + pages + "\n" + (here / "oracle/retire.lsrk").read_text()
            + "\n@export_abi\nfn test_te_releases() -> bool:\n\tfacets no_gc, fuel\n"
              f"\treturn te_release_cases(data: {data}, count: {count})\n")


def link(run):
    run("clang", "-std=c11", "-O3", "-ffp-contract=off", "-c", "retire/retire.c", "-o", "retire.o")
    run("llvm-ar", "rcsD", "libretire.a", "retire.o")
    run("rustc", "--crate-type=rlib", "--crate-name", "release_k", "--edition=2021", "-O",
        "-L", "native=.", "-l", "static=retire", "retire/retire.rs", "-o", "librelease_k.rlib")


def mutations():
    return [
        ("release_tail", "let count=full+1", "let count=full"),
        ("release_short", "if old==as_u32(fifo[0]):", "if old!=as_u32(fifo[0]):"),
        ("release_handle", "lo: job.handle)", "lo: job.handle+1)"),
        ("release_once", "if job.stage!=0 or full", "if job.stage==2 or full"),
        ("release_refusal", "upper:): return 0", "upper:): return 2"),
        ("release_empty", "let more=job.remaining!=0", "let more=job.remaining>1"),
        ("release_max", "full>16777215", "full>16777216"),
    ]
