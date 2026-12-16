"""Attribute allocation requests from the two joined, single-threaded probes.

Run from the crate root after ./check.sh bench-joined producer. Pass its
scratch directory. The original timed binaries and archives are untouched.
"""
import hashlib
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import combined
import contextlib
import io

trial = sys.argv[2:]==["--trial"]
assert len(sys.argv)==2 or trial
bench = Path(sys.argv[1]).resolve()
target = Path(os.environ["CARGO_TARGET_DIR"])
work = Path(tempfile.mkdtemp(prefix="ct-alloc-", dir=target))
stock = bench / "stock-archives"
src = work / "types"
shutil.copytree(bench / "combined-integration/contract/types/src", src)
shutil.copytree(bench / "fixture", work / "fixture")
labels = ["other"]
# Annotate concrete functions in a scratch copy only. A nested call
# charges its own category and restores the caller's category at exit.
files = {
    "checker": ["ct_checker_services", "ct_declaration_services"],
    "component_scope": ["scope_publication/mod"],
    "directory": ["scope_publication/scopes", "scope_publication/bridge"],
    "frame": ["frame", "frames"],
    "scope": ["dr_scope", "dr"],
    "type_encoding": ["ct_ty", "ty_input"],
    "expressions": ["ct_expression_services", "ct_operand_services", "ct_value_services"],
    "algebra": ["ag", "ids", "bounds", "held", "enums", "lists", "list_maximum"],
    "components": ["component", "component/derives", "cp_input"],
    "component_requests": ["cp"],
    "checks": ["checks", "ck_input", "ck_accept", "ck_view", "ck_attr"],
    "check_requests": ["ck"],
    "actions": ["actions", "calls", "call_input", "act_input"],
    "call_requests": ["ca"],
    "holes": ["vnext","holes"],
    "diagnostics": ["sink","surface_arguments"],
}
pattern = re.compile(r"(?m)^ *(?:pub(?:\(\w+\))? )?fn \w+[^;{}]*\{")
if trial:
    import stack_trial
    stack_trial.stage(src)
else:
    for label, stems in files.items():
        labels.append(label)
        hits = 0
        for stem in stems:
            path = src / (stem + ".rs")
            if not path.exists():
                continue
            body, count = pattern.subn(
                lambda m: m[0]+f"\nlet _allocation_guard = crate::cost::enter({len(labels)-1});\n",
                path.read_text())
            path.write_text(body)
            hits += count
        assert hits, label

    with (src/"lib.rs").open("a") as f:
        f.write("""
    #[doc(hidden)]
    pub mod cost {
        use std::sync::atomic::{AtomicUsize as A,Ordering::Relaxed};
        const N:usize=TOTAL;
        static ACTIVE:A=A::new(0);
        pub static CALLS:[A;N]=[const { A::new(0) };N];
        pub static BYTES:[A;N]=[const { A::new(0) };N];
        pub struct Guard(usize);
        impl Drop for Guard { fn drop(&mut self){ACTIVE.store(self.0,Relaxed);} }
        pub fn enter(id:usize)->Guard {Guard(ACTIVE.swap(id,Relaxed))}
        pub fn charge(size:usize) {
            let id=ACTIVE.load(Relaxed);
            CALLS[id].fetch_add(1,Relaxed);
            BYTES[id].fetch_add(size,Relaxed);
        }
    }
    """.replace("TOTAL",str(len(labels))))

# Ask Cargo for the transitive search paths under the pinned toolchain.
# Require the benchmark's archives to match the live release build.
with contextlib.redirect_stdout(io.StringIO()):
    if "RUST_TREE" not in os.environ:
        os.environ["RUST_TREE"]=str(Path(os.environ["LANE_ROOT"])/"rust")
    import run as ctx
    ctx.build_reference()
for path in ctx.archives.values():
    assert ctx.sha(path)==ctx.sha(stock/path.name), path.name
deps = [*ctx.dependencies(),"-Ldependency="+str(bench)]
flags = combined.extern(bench/"libct_ffi.rlib")
def external(*names):
    return [item for name in names for item in ("--extern",f"{name}={stock}/lib{name}.rlib")]

def build(path, *args):
    p = subprocess.run(["rustc","--edition=2021","-O","-Cpanic=abort",path,*deps,*args],
                       cwd=work, capture_output=True, text=True)
    if p.returncode:
        (work/"failure.log").write_text(p.stderr)
        print(work, file=sys.stderr)
        print("\n".join(re.findall(r"(?m)^error.*(?:\n.*){0,4}",p.stderr)[:5]), file=sys.stderr)
        raise SystemExit(p.returncode)

lib=work/"libadapted_types.rlib"
build(src/"lib.rs","--crate-type=rlib","--crate-name="+("stack_types" if trial else "adapted_types"),"-Ccodegen-units=1",
      "-Cembed-bitcode=yes","-Cdebug-assertions=no",
      *external("contract_syntax","exact_num","exact_route","exact_plan","exact_stdlib"),*flags,"-o",lib)
print("Joined source",hashlib.sha256((bench/"ct.lsrk").read_bytes()).hexdigest())
shutil.copy("oracle/refinement_inputs.rs",work)
if trial:
    stack_trial.measure(work,bench,lib,external,flags,build,ctx)
    sys.exit(0)

for name,alias,reference in [
    ("checker","adapted_types","contract_types"),
    ("producer_bench","contract_types","shipping_types"),
]:
    # Count only the mixed arm. The stock/control passes are still run
    # and the original program asserts the same checker observations.
    entry=work/(name+".rs")
    script=Path("oracle",entry.name).read_text()
    before="let before = trace::snapshot();"
    after="let after = trace::snapshot();"
    assert script.count(before)==script.count(after)==1
    script=script.replace(before,"""let start_cost = costs();
            """+before).replace(after,after+"""
                let end_cost = costs();
                if at==2 {
                    let (mut count,mut bytes)=(0,0);
                    for (id,((n,b),(x,y))) in end_cost.iter().zip(start_cost.iter()).enumerate(){
                        count+=n-x;
                        bytes+=b-y;
                        println!("cost {id} {} {}",n-x,b-y);
                    }
                    assert_eq!((count as u64,bytes as u64),(after.0-before.0,after.1-before.1));
                }""")
    script+="""
fn costs()->[(usize,usize);TOTAL] {
    use ALIAS::cost::{CALLS,BYTES};
    use std::sync::atomic::Ordering::Relaxed;
    std::array::from_fn(|i|(CALLS[i].load(Relaxed),BYTES[i].load(Relaxed)))
}
""".replace("TOTAL",str(len(labels))).replace("ALIAS",alias)
    entry.write_text(script)
    meter=Path("oracle/meter.rs").read_text()
    anchor="unsafe { System.alloc(layout) }"
    assert meter.count(anchor)==1
    (work/"meter.rs").write_text(meter.replace(anchor,alias+"::cost::charge(layout.size());\n"+anchor))
    build(entry,"-Clto=thin","--cfg","trace","--extern",f"{alias}={lib}",
          "--extern",f"{reference}={stock}/libcontract_types.rlib",
          *external("contract_syntax","exact_plan"),*flags,"-o",work/name)
    output=subprocess.check_output([work/name],text=True)
    original=subprocess.check_output([bench/name],text=True)
    lines=output.splitlines()
    assert [s for s in lines if not s.startswith("cost ")]==original.splitlines()
    print(name,"allocations bytes")
    rows=[tuple(map(int,s.split()[1:])) for s in lines if s.startswith("cost ")]
    assert len(rows)==len(labels)
    for i,n,b in sorted(rows,key=lambda x:-x[2]):
        print(labels[i],n,b)
    print(original,end="")
