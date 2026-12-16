"""Rebind production dispatch in a private workspace. Tests stay byte-identical."""
from collections import Counter
import hashlib
import os
from pathlib import Path
import re
from adapter import trace
import subprocess

here=Path(__file__).parent

def adapter(name):
    return "\n"+trace.instrument((here/(name+".rs")).read_text())+"\n"

def overlay(tree,rust,abi,bindings):
    columns,regions,sources=bindings
    rel=Path("engine/core-plan")
    src=tree/rel/"src"
    original=rust/rel/"src"
    for f in ["binding.rs","probes.rs","observe.rs"]:
        (src/f).unlink(missing_ok=True)
    text=(original/"columns.rs").read_text()
    text=(text[:text.index("pub const COLUMNS")] + columns + adapter("columns") +
          text[text.index("#[cfg(test)]"):])
    (src/"columns.rs").write_text(text)
    text=(original/"regions.rs").read_text()
    text=(text[:text.index("/// The keyed forest")] + adapter("regions") +
          regions + adapter("selection"))
    (src/"regions.rs").write_text(text)
    text=(original/"links.rs").read_text()
    holders=trace.instrument((here/"holders.rs").read_text(),trace.holders)
    text=(text[:text.index("/// Shared plan reference")] + holders +
          text[text.index("/// The plan a session"):text.index("impl IntoPlan for PlanRef")] +
          adapter("plan") + text[text.index("/// The source book"):])
    text=text.replace("pub struct SourceLinks {","pub struct SourceLinks {\n    selector: u16,")
    text=text[:text.index("impl SourceLinks {")] + sources + adapter("sources") + text[text.index("/// Capabilities of generated entries"):]
    for start,end in [("pub fn needs_layout(","pub type LaunchRoute"),("impl RouteLinks {","/// Scroll ports"),
                      ("pub(crate) fn forest(","pub type RegionRender"),("/// A row's field as","pub(crate) const REGION_ROWS")]:
        i=text.index(start)
        text=text[:i]+text[text.index(end,i):]
    i=text.index("        let forest: &exact_core_regions::template::Forest")
    text=text[:i]+"        let forest=forest(program)?;\n"+text[text.index("        forest.render(",i):]
    for before,after in [
        ("rows: |program| forest(program).ok()?.rows_region()", "rows: kept_rows"),
        ("forest(program)?.occurrences(", "forest_request(program, 2)?.unwrap().occurrences("),
        ("forest(program)?.occurrence(", "forest_request(program, 3)?.unwrap().occurrence("),
    ]:
        assert text.count(before)==1
        text=text.replace(before,after)
    (src/"links.rs").write_text(text+adapter("links"))
    # Install only the two consumers of the links contracts. The Rust
    # reference, tests and other build products remain untouched.
    text=(original/"inspection.rs").read_text()
    i=text.index("let edge_missing = SELECT & BOUND_STYLE")
    end=text.index(";",i)+1
    text=text[:i]+"""let edge = rule.style();
                    let edge_missing = crate::links::edge_missing(
                        SELECT, links.product, b.id,
                        edge.is_some_and(|p| p.border_width_side().is_some()),
                        edge.is_some_and(|p| p.border_style_side().is_some()),
                    );"""+text[end:]
    (src/"inspection.rs").write_text(text)
    text=(original/"field.rs").read_text()
    i=text.index("    let descriptions = descriptions.filter(")
    end=text.index("\n}",i)+2
    text=text[:i]+"""    move |field, turn, node, value| {
        repeated_call::<SELECT>(plan, columns, paint, descriptions, field, turn, node, value)
    }
}"""+text[end:]+adapter("repeated")
    (src/"field.rs").write_text(text)
    (src/"cp_port.rs").write_text(trace.bindings(abi))
    (src/"lib.rs").write_text((original/"lib.rs").read_text()+"\nmod cp_port;\n")
    build=(rust/rel/"build.rs").read_text()
    assert build.count("fn main() {")==1
    (tree/rel/"build.rs").write_text(build.replace("fn main() {",'''fn main() {
        println!("cargo:rustc-link-search=native={}",env!("CP_ABI"));
        println!("cargo:rustc-link-lib=static=links");
        println!("cargo:rustc-link-lib=static=plans");
        println!("cargo:rerun-if-changed={}/libplans.a",env!("CP_ABI"));
        println!("cargo:rerun-if-changed={}/liblinks.a",env!("CP_ABI"));'''))
    assert (src/"columns_tests.rs").read_bytes()==(original/"columns_tests.rs").read_bytes()

def finished(row,tests,output):
    # Never accept an incomplete Cargo run, even if both sides stopped
    # after some tests. Nonzero exits must report actual failed tests.
    counts=Counter()
    for (_,result),n in tests.items():
        counts[result]+=n
    if not row["passed"] or [counts[k] for k in ("ok","FAILED","ignored")]!=[
            row[k] for k in ("passed","failed","ignored")]:
        return False
    if not row["exit"]: return row["failed"]==0
    errors=[line for line in output.splitlines() if line.startswith("error")]
    return (row["exit"]==101 and row["failed"]>0 and
            any(line.startswith("error: test failed,") for line in errors) and
            all(re.match(r"error: (test failed,|[0-9]+ targets? failed:)",line) for line in errors)
            and "process didn't exit successfully" not in output)


def matches(row):
    return (row["completed"] and row["same_outcomes"] and row["same_exit"]
            and row.get("same_census",True) and "missing_trace" not in row)


def integrate(c,tree):
    abi=c.work/"abi"
    from adapter.wiring import wiring
    overlay(tree,c.rust,abi,wiring(c))
    failed=False
    outcomes={}
    for mode,cwd in [("stock",c.rust),("adapted",tree)]:
        census=c.work/(mode+".tsv")
        env=dict(os.environ,CP_ABI=str(abi),EXACT_CORE_PLAN_CENSUS_OUTPUT=str(census))
        # The stock and adapted packages have identical Cargo identities.
        # Their build scripts must never share cached linker directives.
        if mode=="adapted":
            env["CARGO_TARGET_DIR"]=str(c.work/"adapted-target")
        for package in ["exact-core-plan","exact-core-cost"]:
            # exact-engine-cost samples the process-wide instruction counter.
            threads=1 if package=="exact-core-cost" else 2
            cmd=["cargo","test",*c.cargo,"--no-fail-fast","-p",package,"--",f"--test-threads={threads}"]
            if mode=="adapted":
                audit=c.work/("audit-"+package)
                audit.mkdir()
                env["CP_AUDIT_DIR"]=str(audit)
            log=c.work/(mode+"-"+package+".log")
            print(mode,package,flush=True)
            with log.open("w") as out:
                proc=subprocess.run(cmd,cwd=cwd,env=env,stdout=out,stderr=subprocess.STDOUT)
            text=log.read_text()
            tests=Counter(re.findall(r"^test (.+?) \.\.\. (ok|FAILED|ignored)",text,re.M))
            counts=re.findall(r"^test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;",text,re.M)
            passed,bad,ignored=(sum(int(row[i]) for row in counts) for i in range(3))
            row=dict(mode=mode,package=package,command=cmd,exit=proc.returncode,passed=passed,failed=bad,ignored=ignored,
                     failures=[n for n,result in tests if result=="FAILED"])
            if mode=="adapted":
                row["CARGO_TARGET_DIR"]="$BUILD/adapted-target"
            if package=="exact-core-plan":
                row["column_cases"]=[n for n,result in tests if n.startswith("columns::tests::") and result=="ok"]
                if census.exists():
                    row["census_sha256"]=hashlib.sha256(census.read_bytes()).hexdigest()
                    row["census"]=census.read_text().splitlines()[:3]
            row["completed"]=finished(row,tests,text)
            if mode=="stock":
                outcomes[package]=(tests,proc.returncode)
                if not row["completed"]: failed=True
            else:
                row["early_returns_refused"]=sorted(p.name for p in audit.iterdir())
                row["same_outcomes"]=tests==outcomes[package][0]
                row["same_exit"]=proc.returncode==outcomes[package][1]
                if package=="exact-core-plan":
                    if "binding" not in row["early_returns_refused"]:
                        row["missing_trace"]="binding"
                    stock=c.work/"stock.tsv"
                    row["same_census"]=(stock.is_file() and stock.stat().st_size>0 and
                                        census.is_file() and stock.read_bytes()==census.read_bytes())
                row["matches_stock"]=matches(row)
                if not row["matches_stock"]: failed=True
            if proc.returncode or not row["completed"] or not row.get("matches_stock",True):
                row["diagnostics"]=[line for line in text.splitlines() if line.startswith(("census differs","error", "thread '"))][:12]
                if not passed: print(text[-1800:],flush=True)
            print(row,flush=True)
            c.rungs["3"].append(row)
    for mode,cwd in [("stock",c.rust),("adapted",tree)]:
        check_holders(c,mode,cwd,abi)
    observed={name for r in c.rungs["3"] for name in r.get("early_returns_refused",[])}
    required=trace.required_entries()
    c.evidence["adapter_controls"]=dict(entries=sorted(required),count=len(required),
        early_returns_refused=len(required & observed),same_answer_refused=len(required & observed),
        missing=sorted(required-observed))
    if required-observed: failed=True
    c.evidence["matches_stock"]=all(r["completed"] and r.get("matches_stock",True)
                                    for r in c.rungs["3"] if "package" in r)
    c.evidence["packages_passed"]=all(not r["exit"] for r in c.rungs["3"] if "package" in r)
    reject_state_bypass(c,tree,abi)
    reject_binding_bypass(c,tree,abi)
    if failed: raise SystemExit("integration failed, see rung 3 in evidence.json")


def reject_binding_bypass(c,tree,abi):
    """Repeat the independent fault with the real Rust callback in scratch."""
    rel=Path("engine/core-plan/src/regions.rs")
    original=(c.rust/rel).read_text()
    path=tree/rel
    clean=path.read_text()
    rust_body=original.split("        |b| {",1)[1].split("\n        },\n    )",1)[0]
    marker="crate::cp_port::binding(|b| {"
    start=clean.index(marker)+len(marker)
    end=clean.index("\n        }),\n    )",start)
    mutant=clean[:start]+rust_body+clean[end:]
    assert "k::cp_links_components(" in mutant and "k::cp_links_shape(" not in mutant
    reject_bypass(c,tree,abi,path,clean,mutant,"binding","Rust binding with K scopes",[])


def reject_state_bypass(c,tree,abi):
    # Keep the enclosing guard and return the pinned Rust answer without K.
    rel=Path("engine/core-plan/src/columns.rs")
    stock=(c.rust/rel).read_text()
    path=tree/rel
    clean=path.read_text()
    body=stock.split("fn state(",1)[1].split("{",1)[1].split("\n}",1)[0]
    start=clean.index("|| {",clean.index('checked("state",'))+4
    end=clean.index("\n})",start)
    assert "read(p," in clean[start:end]
    mutant=clean[:start]+"\nlet properties=p;"+body+clean[end:]
    reject_bypass(c,tree,abi,path,clean,mutant,"state","Rust state without K",["columns::tests::"])


def reject_bypass(c,tree,abi,path,clean,mutant,entry,fault,filters):
    cmd=["cargo","test",*c.cargo,"-p","exact-core-plan","--lib",*filters,"--","--test-threads=2"]
    env=dict(os.environ,CP_ABI=str(abi),CARGO_TARGET_DIR=str(c.work/"adapted-target"))
    log=c.work/(entry+"-bypass.log")
    try:
        path.write_text(mutant)
        with log.open("w") as out:
            result=subprocess.run(cmd,cwd=tree,env=env,stdout=out,stderr=subprocess.STDOUT)
    finally:
        path.write_text(clean)
    output=log.read_text()
    message=f"adapter {entry} skipped K"
    failures=re.findall(r"^test (.+?) \.\.\. FAILED",output,re.M)
    refused=bool(result.returncode and failures and message in output)
    row=dict(command=cmd,exit=result.returncode,cwd="$BUILD/overlay",fault=fault,
             CARGO_TARGET_DIR="$BUILD/adapted-target",refused=refused,failed_tests=len(failures),
             skipped_call_panics=output.count(message))
    c.rungs["3"].append(row)
    print(row,flush=True)
    if not refused:
        raise RuntimeError(entry+" bypass did not trigger the guard\n"+output[-1200:])

def check_holders(c,mode,tree,abi):
    """Link a separate client without changing either package's tests."""
    import json
    audit=c.work/("holders-"+mode)
    audit.mkdir()
    env=dict(CP_AUDIT_DIR=str(audit))
    args=["rustc","--edition=2024","--test"]
    if mode=="adapted":
        env.update(CARGO_TARGET_DIR=str(c.work/"adapted-target"),CP_ABI=str(abi))
        args+=["--cfg","cp_adapted","-Lnative=abi","-lstatic=links","-lstatic=plans"]
    build=c.run(3,"cargo","test",*c.cargo,"-p","exact-core-plan","--no-run",
                "--message-format=json",cwd=tree,extra_env=env,holder_probe=mode)
    libs=[Path(f) for line in build.splitlines() for f in json.loads(line).get("filenames",[])
          if f.endswith((".rlib",".so",".dylib"))]
    for name in ["exact_core_plan","exact_plan"]:
        lib,=[f for f in libs if f.name.startswith(f"lib{name}-") or f.name==f"lib{name}.rlib"]
        args+=["--extern",f"{name}={lib}"]
    binary="plan_ref_"+mode
    args+=sorted({f"-Ldependency={f.parent}" for f in libs})
    c.run(3,*args,c.root/"repro/plan_ref.rs","-o",binary,holder_probe=mode)
    output=c.run(3,"./"+binary,extra_env=env,holder_probe=mode)
    cases=sorted(re.findall(r"^test (.+?) \.\.\. ok$",output,re.M))
    assert cases and len(cases)==(c.root/"repro/plan_ref.rs").read_text().count("#[test]")
    events=sorted(p.name for p in audit.iterdir())
    c.rungs["3"][-1].update(cases=cases,early_returns_refused=events)
    if mode=="adapted":
        required={"acquire","kept_rows","forest_request",*trace.holders}
        required.update(f"into_plan{i}" for i in range(1,7))
        assert required.issubset(events),required-set(events)
        for fault,reason in [("skip","adapter strong_count skipped K"),
                             ("replace","shared count mismatch")]:
            cmd=["./"+binary,"--exact","independent_holders_outlive_the_session_handle"]
            result=subprocess.run(cmd,cwd=c.work,env=dict(os.environ,CP_HOLDER_FAULT=fault),
                                  capture_output=True,text=True)
            refused=result.returncode!=0 and reason in result.stdout+result.stderr
            c.rungs["3"].append(dict(command=cmd,exit=result.returncode,holder_fault=fault,
                                      refused=refused,diagnostic=reason if refused else result.stdout[-600:]))
            assert refused,(fault,result.stdout,result.stderr)
