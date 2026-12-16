"""Differential over the Rust items and whitespace adapters, including malformed bytes."""
import json
import shutil
import controls
import check as q
import stage


def build():
    deps = q.dependency_paths(q.run, q.prepare("stock"))
    dest = q.scratch/"adapter"
    dest.mkdir(exist_ok=True)
    for name in ("work.rs", "items.rs", "whitespace.rs"):
        shutil.copyfile(q.scratch/"stock/text/engine/src"/name, dest/name)
    work = dest/"work.rs"
    work.write_text(work.read_text().replace("    steps: u8,", "    pub(crate) steps: u8,"))
    stage.stage(dest)
    (q.scratch/"flow.lsrk").write_text(q.sources())
    q.run(q.laser, "build", "flow.lsrk", "--target=native64", "--lean", "--release", "--emit-abi", "abi")
    q.run("clang", "-std=c11", "-O3", "-ffp-contract=off", "-c", "abi/flow.c", "-o", "flow.o")
    q.linked.binding(False)
    q.paragraph.owner(q.run)
    q.run("rustc", "--crate-type=rlib", "--crate-name", "paragraph_k", "--edition=2021", "-O",
          "-L", "native=.", "-l", "static=paragraph", "paragraph/paragraph.rs", "-o", "libparagraph_k.rlib")
    shutil.copyfile(q.oracle/"generated.rs", q.scratch/"generated.rs")
    q.run("rustc", "--edition=2021", "-O", "-C", "panic=abort", "-C", "lto=thin", "-C", "codegen-units=1", "-L", "native=.", "-L", "dependency=.", *deps,
          "--extern", f"exact_text={q.release}/libexact_text.rlib",
          "--extern", f"exact_layout={q.release}/libexact_layout.rlib",
          "--extern", "engine_k=libengine_k.rlib", "--extern", "paragraph_k=libparagraph_k.rlib",
          "generated.rs", "-o", "generated")
    return deps


if __name__ == "__main__":
    pin=q.compiler_pin()
    version=q.run(q.laser, "--version").strip()
    assert "git="+pin in version
    deps=build()
    valid, invalid=map(int, q.run("./generated", "1000000").split())
    assert min(valid, invalid)>=1000000 and pin==q.compiler_pin()
    faults=controls.controls(deps)
    assert q.compiler_pin()==pin
    result=dict(controls=faults,ok=True, rust_pin=q.rust_pin, compiler_pin=pin, compiler=version,
                rustc=q.run("rustc","--version").strip(), valid=valid, invalid=invalid, commands=q.commands)
    (q.here/"generated.json").write_text(json.dumps(result,indent=2)+"\n")
    print(valid, invalid)
