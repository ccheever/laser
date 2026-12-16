"""Run public edge inputs, counting completed native calls in a probe-only binding."""
import difflib, hashlib, json, re, shutil
import lend
from pathlib import Path

METHODS = "init step need intrinsic contribute area edges another edge finish".split()

def measured_library(run,abi,work):
    # Mark only successful returns from the generated FFI calls. A call to a
    # different session method cannot satisfy the method under observation.
    src=(abi/"sizing.rs").read_text()
    marks=[]
    for i,name in enumerate(METHODS):
        pattern=rf"(?ms)(^    pub fn r#{name}\(.*?^        status\([^\n]*\)\?;)"
        src,n=re.subn(pattern,rf"\1\n        super::SEEN.fetch_or({1<<i},std::sync::atomic::Ordering::Relaxed);",src)
        assert n==1,name
        marks.append(f'"{name}" => {1<<i},')
    src+="""
use std::sync::atomic::{AtomicU32,Ordering::Relaxed};
static SEEN: AtomicU32=AtomicU32::new(0);
static MISSED: AtomicU32=AtomicU32::new(0);
pub fn reset(){ SEEN.store(0,Relaxed); }
pub fn require(name:&str){
    let bit=match name {
"""+"\n".join(marks)+"""
        _ => unreachable!(),
    };
    if SEEN.load(Relaxed)&bit==0 { MISSED.fetch_or(bit,Relaxed); }
}
pub fn skipped()->u32 { MISSED.load(Relaxed) }
"""
    binding=work/"observed.rs"
    binding.write_text(src)
    lib=work/"libobserved.rlib"
    run("rustc","--edition=2021","--crate-type=rlib","--crate-name","gd_sizing",binding,
        "-Lnative="+str(abi),"-lstatic=gd","-o",lib)
    return lib

def altered_library(run,work,laser):
    # Compile a second K owner that changes successful answers. The candidate
    # adapter and its input stay identical, including the generated call mask.
    folder=work/"altered"
    folder.mkdir()
    src=folder/"sizing.lsrk"
    text=(work/src.name).read_text()
    edits=[
        ("return as_i64(a.inner)", "return as_i64(as_u64(a.inner)^1)"),
        ("dst[0]=as_u64(t.base)", "dst[0]=as_u64(t.base)^1"),
        ("dst[1]=as_u64(t.start)", "dst[1]=as_u64(t.start)^1"),
        ("dst[2]=as_u64(t.fr_frozen)", "dst[2]=as_u64(t.fr_frozen)^1"),
        ("result[2]=as_u64(axis.inner)", "result[2]=as_u64(axis.inner)^1"),
        ("return gd_axis_sizing_contribution_need(slots:", "return 2-gd_axis_sizing_contribution_need(slots:"),
        ("if gd_axis_sizing_intrinsic_or_flexible(slots:", "if not gd_axis_sizing_intrinsic_or_flexible(slots:"),
        ("return gd_axis_sizing_needs_definite_pass(states[0])", "return not gd_axis_sizing_needs_definite_pass(states[0])"),
        ("dst[0]=as_u64(area.start)", "dst[0]=as_u64(area.start)^1"),
        ("dst[1]=as_u64(area.size)", "dst[1]=as_u64(area.size)^1"),
        ("dst[0]=as_u64(pair.first)", "dst[0]=as_u64(pair.first)^1"),
        ("dst[1]=as_u64(pair.last)", "dst[1]=as_u64(pair.last)^1"),
        ("return gd_axis_sizing_positioned_edge(s:, tracks:, line:, start:)",
         "let value=gd_axis_sizing_positioned_edge(s:, tracks:, line:, start:)\n\t\tif value==GD_SZ_MISSING: return 57\n\t\treturn as_i64(as_u64(value)^1)"),
    ]
    for before,after in edits:
        assert text.count(before)==1,before
        text=text.replace(before,after)
    src.write_text(text)
    abi=folder/"abi"
    run(laser,"build",src,"--owner","GdSizing","--lean","--release","--emit-abi",abi,"--static-lib",abi/"libgd.a")
    return measured_library(run,abi,folder)

def core(data):
    # The audit axes follow altered answers into other control paths, so the
    # altered and discard controls use the remaining rows. The audit rows are
    # compared with Rust directly.
    return "".join(line for line in data.splitlines(True) if not line.startswith("audit\t"))

def altered_answers(data):
    def bit(m):
        return str(int(m[0])^1)
    def row(m):
        base,start,frozen=m.groups()
        return f"({int(base)^1}, {int(start)^1}, {str(frozen=='false').lower()},"
    out=[]
    for line in data.splitlines():
        fields=line.split("\t")
        kind=fields[0]
        if fields[-1].startswith("panic"):
            pass
        elif fields[1].startswith("panic"):
            # The rows a panicking finalizer leaves are read back from K.
            fields[2]=re.sub(r"\((-?\d+), (-?\d+), (true|false),",row,fields[2])
        elif kind=="axis":
            for j in (4,5,7):
                fields[j]=re.sub(r"-?\d+",bit,fields[j])
            fields[6]=str(fields[6]=="false").lower()
        elif kind=="collect":
            assert fields[2:]==["Full","true"]
            fields[2:]=["None","false"]
        elif kind=="edge":
            fields[-1]="57" if fields[-1]=="none" else str(int(fields[-1])^1)
        else:
            fields[1]=str(int(fields[1])^1)
            fields[2]=re.sub(r"\((-?\d+), (-?\d+), (true|false),",row,fields[2])
        out.append("\t".join(fields))
    return "\n".join(out)+"\n"

def discard_result(adapter,stock):
    # Reproduce A1. Run the real adapter including all reads, restore the
    # three output fields, then return the stock calculation on those inputs.
    sig="pub(crate) fn finalize_simple_tracks("
    original=stock[stock.index(sig):]
    helpers=stock[stock.index("#[derive(Clone, Copy, Default)]"):stock.index("#[inline]\nfn merge_single")]
    wrapper=original[:original.index("{")+1]+"""
    let saved: Vec<_> = tracks.iter().map(|t| (t.base, t.start, t.fr_frozen)).collect();
    let _ = through_k(tracks, gap, basis, min, max, align);
    for (t, (base, start, frozen)) in tracks.iter_mut().zip(saved) {
        t.base = base;
        t.start = start;
        t.fr_frozen = frozen;
    }
    fallback::finalize_simple_tracks(tracks, gap, basis, min, max, align)
}
"""
    return (adapter.replace(sig,"fn through_k(",1)+"\n"+wrapper+
            "mod fallback { use super::*;\n"+helpers+original+"\n}\n")

def samples(run,rust,work,abi,laser):
    logs=run("cargo","build","--offline","--locked","-p","exact-layout-grid","--message-format=json",cwd=rust)
    libs=[Path(f) for line in logs.splitlines() for f in json.loads(line).get("filenames",[]) if f.endswith(".rlib")]
    layout,=[p for p in libs if p.name.startswith("libexact_layout-")]
    lib=measured_library(run,abi,work)
    src=work/"edge_src"
    shutil.copytree(rust/"layout/grid/src",src)
    shutil.copyfile("oracle/edges.rs",src/"edges.rs")
    lend.install(src)
    driver=src/"driver.rs"
    frame=(src/"lib.rs").read_text()
    sizing=src/"sizing.rs"
    stock=sizing.read_text()
    adapter=Path("oracle/adapter/sizing.rs").read_text()

    def execute(code,mode,label,binding=lib):
        # Every variant except the stock module borrows coverage through the
        # placement accessor, which the stock frame lends from its own map.
        native=code!=stock
        sizing.write_text(lend.adapter(code) if native else code)
        driver.write_text((lend.frame(frame) if native else frame)+"\nmod lend; mod edges; fn main(){edges::run();}\n")
        dest=work/(label+"_"+mode)
        flags=config_flags(mode)
        if native: flags+=["--cfg","adapter"]
        run("rustc","--edition=2021",driver,*flags,
            *["-Ldependency="+str(d) for d in sorted({p.parent for p in libs})],
            "--extern=exact_layout="+str(layout),"--extern=gd_sizing="+str(binding),"-o",dest,cwd=rust)
        data,mask=run(dest).rsplit("skipped\t",1)
        return data,[m for i,m in enumerate(METHODS) if int(mask)&(1<<i)]

    # A full Rust fallback and the narrower A3 fallback produce the right
    # numbers. Both must fail the same call check as the real candidate.
    altered=altered_library(run,work,laser)
    refs={}
    for mode in CONFIGS:
        ref,skips=execute(stock,mode,"rust")
        refs[mode]=ref
        assert skips==METHODS,skips
        data,missing=execute(adapter,mode,"adapter")
        yield mode,ref,data,missing
        changed,missing=execute(adapter,mode,"altered",altered)
        changed,expected=core(changed),altered_answers(core(ref))
        assert not missing,missing
        if changed!=expected:
            diff="".join(difflib.unified_diff(expected.splitlines(True),changed.splitlines(True)))
            raise AssertionError(f"{mode}: adapter discarded K output\n"+diff[:1800])
    signature="pub(crate) fn finalize_simple_tracks("
    helpers=stock[stock.index("#[derive(Clone, Copy, Default)]"):stock.index("#[inline]\nfn merge_single")]
    skip=adapter[:adapter.index(signature)]+helpers+stock[stock.index(signature):]
    # The bypass and discard variants are release builds.
    ref=refs["release"]
    data,missing=execute(skip,"release","bypass")
    assert missing==["finish"],missing
    assert data==ref,"".join(difflib.unified_diff(ref.splitlines(True),data.splitlines(True)))[:2500]
    discarded=discard_result(adapter,stock)
    data,missing=execute(discarded,"release","discard")
    assert data==ref and not missing,missing
    changed,missing=execute(discarded,"release","discard_altered",altered)
    changed,ref=core(changed),core(ref)
    expected=altered_answers(ref)
    assert not missing and changed!=expected
    assert changed.split("collect\t")[0]==ref.split("collect\t")[0]
    assert changed.split("collect\t")[1:]==expected.split("collect\t")[1:]

def check_edges(run,rust,work,abi,laser):
    modes={}
    for mode,ref,data,missing in samples(run,rust,work,abi,laser):
        assert not missing, f"{mode}: no completed K call for {missing}"
        vectors=Path("oracle")/("edges-"+mode+".tsv")
        assert vectors.read_text()==ref, f"Rust answers changed in {vectors}"
        if ref!=data:
            raise AssertionError("".join(difflib.unified_diff(ref.splitlines(True),data.splitlines(True)))[:2500])
        modes[mode]=dict(rows=len(data.splitlines()),sha256=hashlib.sha256(data.encode()).hexdigest())
    return dict(modes=modes,checked_methods=METHODS,rust_fallbacks_refused=METHODS,finalizer_only_refused=True,
                altered_k_outputs=list(modes),discarded_finalizer_refused=True)

# The four settings of debug assertions and overflow checks, set independently.
# Debug assertions also select the dependency build: the step's debug charge
# exists only in the dev profile of the layout crate.
CONFIGS={"release":("no","no"),"debug":("yes","yes"),"debug_wrapping":("yes","no"),"release_checked":("no","yes")}

def config_flags(mode):
    assertions,checks=CONFIGS[mode]
    return ["-O","-Cdebug-assertions="+assertions,"-Coverflow-checks="+checks]

def release_sweep(run,rust,work,abi,target):
    # Rust wraps on overflow without overflow checks and panics with them,
    # whatever debug assertions say. The adapter learns which from Rust's own
    # arithmetic, so the same inputs are compared in all four settings.
    src=work/"sweep_src"
    shutil.copytree(rust/"layout/grid/src",src)
    shutil.copyfile("oracle/sweep.rs",src/"sweep.rs")
    (src/"candidate.rs").write_text(lend.adapter(Path("oracle/adapter/sizing.rs").read_text()))
    lend.install(src)
    driver=src/"driver.rs"
    driver.write_text((src/"lib.rs").read_text()+"\nmod lend; mod candidate; mod sweep; fn main(){sweep::run();}\n")
    reports={}
    for mode in CONFIGS:
        flags=config_flags(mode)
        # The release profile aborts on panic. Catching a panic as a result
        # needs unwinding, in its own target directory; nothing else changes.
        profile=["--release","--config",'profile.release.panic="unwind"',"--target-dir",str(target/"sweep-unwind")] if CONFIGS[mode][0]=="no" else []
        logs=run("cargo","build","--offline","--locked",*profile,"-p","exact-layout-grid","--message-format=json",cwd=rust)
        libs=[Path(f) for line in logs.splitlines() for f in json.loads(line).get("filenames",[]) if f.endswith(".rlib")]
        layout,=[p for p in libs if p.name.startswith("libexact_layout-")]
        lib=work/f"libcandidate_{mode}.rlib"
        run("rustc","--edition=2021","--crate-type=rlib","--crate-name","gd_sizing",*flags,abi/"sizing.rs",
            "-Lnative="+str(abi),"-lstatic=gd","-o",lib)
        run("rustc","--edition=2021",driver,*flags,
            *["-Ldependency="+str(d) for d in sorted({p.parent for p in libs})],
            "--extern=exact_layout="+str(layout),"--extern=gd_sizing="+str(lib),"-o",work/("sweep_"+mode),cwd=rust)
        report=json.loads(run(work/("sweep_"+mode)))
        if mode=="release":
            # The owner-level vectors in cases.tsv are Rust release answers.
            cases=Path("oracle/cases.tsv").read_text()
            ids=[line.split("\t")[0] for line in cases.splitlines()]
            assert run(work/"sweep_release","export",*ids)==cases, "Rust answers changed in oracle/cases.tsv"
            report["exported_cases"]=len(ids)
        # R9: the same sweep linked to a K owner whose answers were changed
        # must stop at a case of each entry point.
        altered=work/"altered"/"abi"
        assert (altered/"libgd.a").exists()
        lib=work/f"libaltered_{mode}.rlib"
        run("rustc","--edition=2021","--crate-type=rlib","--crate-name","gd_sizing",*flags,altered/"sizing.rs",
            "-Lnative="+str(altered),"-lstatic=gd","-o",lib)
        run("rustc","--edition=2021",driver,*flags,
            *["-Ldependency="+str(d) for d in sorted({p.parent for p in libs})],
            "--extern=exact_layout="+str(layout),"--extern=gd_sizing="+str(lib),"-o",work/("sweep_altered_"+mode),cwd=rust)
        assert "finalize case " in run(work/("sweep_altered_"+mode),reject=True)
        assert "axis case " in run(work/("sweep_altered_"+mode),"axes",reject=True)
        assert report["cases"]>=1_000_000 and report["axes"]>=1_000_000
        assert min(report[k] for k in ("max_weights","min_weights","frozen","axis_collects","axes_done","axes_with_saturated_factors"))>0
        reports[mode]=report
    # Saturated products and summed deltas wrap without overflow checks and
    # panic with them, on both sides, whatever debug assertions say.
    for checked,wrapping in (("debug","debug_wrapping"),("release_checked","release")):
        assert reports[wrapping]["panics"]<reports[checked]["panics"], (checked,wrapping)
        assert reports[wrapping]["axis_panics"]<reports[checked]["axis_panics"], (checked,wrapping)
    return dict(reports,generator_sha256=hashlib.sha256(Path("oracle/sweep.rs").read_bytes()).hexdigest())
