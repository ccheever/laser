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
    for name in ("generated.rs","audit.rs","audit_cases.rs","graphs.rs"):
        shutil.copyfile(q.oracle/name, q.scratch/name)
    q.run("rustc", "--edition=2021", "-O", "-C", "panic=abort", "-C", "lto=thin", "-C", "codegen-units=1", "-L", "native=.", "-L", "dependency=.", *deps,
          "--extern", f"exact_text={q.release}/libexact_text.rlib",
          "--extern", f"exact_layout={q.release}/libexact_layout.rlib",
          "--extern", "engine_k=libengine_k.rlib", "--extern", "paragraph_k=libparagraph_k.rlib",
          "generated.rs", "-o", "generated")
    return deps


def overflow():
    log=q.run("cargo","build","--locked","--offline","-p","exact-text","-p","exact-layout","--message-format=json",
          cwd=q.scratch/"stock")
    debug=q.release.parent/"debug"
    paths={str(q.Path(file).parent) for entry in map(json.loads,filter(lambda x:x.startswith("{"), log.splitlines()))
           if entry["reason"]=="compiler-artifact" for file in entry["filenames"]
           if file.endswith((".rlib",".rmeta"))}
    deps=[arg for path in sorted(paths) for arg in ("-L","dependency="+path)]
    shutil.copyfile(q.oracle/"overflow.rs",q.scratch/"overflow.rs")
    results={}
    for checks,assertions in [("yes","no"),("no","yes")]:
        q.run("rustc","--edition=2021","-C","overflow-checks="+checks,"-C","debug-assertions="+assertions,
              "-L","native=.","-L","dependency=.",*deps,
              "--extern",f"exact_text={debug}/libexact_text.rlib",
              "--extern",f"exact_layout={debug}/libexact_layout.rlib",
              "--extern","engine_k=libengine_k.rlib","--extern","paragraph_k=libparagraph_k.rlib",
              "overflow.rs","-o","overflow")
        results[checks]=int(q.run("./overflow",checks))
    return results


if __name__ == "__main__":
    pin=q.compiler_pin()
    version=q.run(q.laser, "--version").strip()
    assert "git="+pin in version
    deps=build()
    if q.sys.argv[1:]==["large"]:
        sizes=list(map(int,q.run("./generated","large").split()))
        assert sizes==[2**31,2**31,2**31,1] and pin==q.compiler_pin()
        result=dict(ok=True,rust_pin=q.rust_pin,compiler=version,compiler_pin=pin,
                    rustc=q.run("rustc","--version").strip(),input_bytes=sizes[0],
                    borrowed_bytes=sizes[1],owned_bytes=sizes[3],commands=q.commands)
        (q.here/"large.json").write_text(json.dumps(result,indent=2)+"\n")
        print(sizes)
        raise SystemExit(0)
    valid, invalid, extra, audits=map(int, q.run("./generated", "1000000").split())
    assert min(valid, invalid)>=1000000 and pin==q.compiler_pin()
    checked=overflow()
    faults=controls.controls(deps)
    assert q.compiler_pin()==pin
    result=dict(audit_cases=audits,cloned_graphs=valid,controls=faults, overflow=checked,ok=True, rust_pin=q.rust_pin, compiler_pin=pin, compiler=version,
                rustc=q.run("rustc","--version").strip(), valid=valid, invalid=invalid, alignment_cases=extra, commands=q.commands)
    (q.here/"generated.json").write_text(json.dumps(result,indent=2)+"\n")
    print(valid, invalid)
