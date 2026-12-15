"""Install an ABI overlay into an isolated copy. No Rust test changes."""
from pathlib import Path
import hashlib, os, re, shutil, subprocess
from collections import Counter

def replace(s, left, right, value):
    begin=s.index(left)
    end=s.index(right,begin)
    return s[:begin]+value+"\n"+s[end:]

def install(dest, abi):
    src=dest/"engine/core-plan/src"
    def adapter(name):
        return Path("oracle/adapter",name+".rs").read_text()
    build=src.parent/"build.rs"
    build.write_text(build.read_text().replace("fn main() {",'''// The host build script imports the same field module for admission.
#[link(name="cppaint",kind="static")]
unsafe extern "C" {}
#[allow(dead_code, unused_imports)]
mod paint_ffi {include!(concat!(env!("PAINT_ABI"),"/paint.rs"));}
fn main() {
    println!("cargo:rerun-if-env-changed=PAINT_ABI");
    let abi=std::env::var("PAINT_ABI").unwrap();
    println!("cargo:rustc-link-search=native={abi}");
    println!("cargo:rustc-link-lib=static=cppaint");
    println!("cargo:rerun-if-changed={abi}/libcppaint.a");
    std::fs::copy(format!("{abi}/traced.rs"),std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("paint_ffi.rs")).unwrap();'''))
    with (src/"lib.rs").open("a") as out:
        out.write('\n#[allow(unused_imports, dead_code)] mod paint_ffi {include!(concat!(env!("OUT_DIR"),"/paint_ffi.rs"));}\n')
    path=src/"paint_field.rs"
    path.write_text(path.read_text().split("impl PaintField")[0]+adapter("field"))
    path=src/"paint.rs"
    s=replace(path.read_text(),"        use exact_schema::SymbolRendering;", "/// A product",'''        let colors=self.symbol_palette.as_deref().unwrap_or_default();
        let result=crate::paint_ffi::cp_paint_inputs_symbol(kind,self.symbol_rendering,colors.len() as u32).unwrap();
        (result as u32,&colors[..(result>>32) as usize])
    }
}
type Apply=[u32;6];''')
    # Keep only public records and const function-pointer constructors.
    units=s[s.index("pub type MetricLink"):s.index("fn declaration_bit(")]
    reader=s[s.index("pub struct Reader<"):s.index("impl<'a> Reader<'a>")]
    s=s[:s.index("impl PartialEq for PaintOp")].replace("use alloc::collections::{BTreeMap, BTreeMap as HashMap};","").replace("use exact_core::table_work::TableWork;","")
    path.write_text(s+adapter("scalar")+units+reader+adapter("rows"))
    path=src/"baked.rs"
    path.write_text(path.read_text().split("/// A plan without")[0].replace("{BTreeMap, BTreeSet}", "BTreeSet")+adapter("baked"))
    # Share the Rust field marshalling between the harness and the adapter.
    codec=Path("oracle/lists.rs").read_text().replace("pub(super) ", "")
    word=codec[codec.index("fn word("):codec.index("fn shadows(")]
    layers=codec[codec.index("fn shadows("):codec.index("fn easing(")]
    layers=layers.replace("shadows(s: &ShadowList)","pack_shadows(layers: &[ShadowLayer])").replace("s.layers()","layers")
    path=src/"shadows.rs"
    s=path.read_text().split("impl PartialEq")[0].replace("pub struct ShadowList {","pub struct ShadowList {\n    bytes: Box<[u8]>,")
    path.write_text(s+"use ShadowColour as C;\n"+word+layers+adapter("shadow"))
    entries=codec[codec.index("fn easing("):codec.index("pub fn emit()")]
    entries=entries.replace("anims(a: &AnimList)","pack_anims(exit:bool,entries:&[AnimEntry])").replace("a.is_exit()","exit").replace("a.entries()","entries")
    path=src/"motion.rs"
    s=path.read_text().split("impl PartialEq")[0].replace("    exit: bool,","    bytes: Box<[u8]>,")
    s=replace(s,"pub fn press_opacity_active","#[derive",'''pub fn press_opacity_active(v:f32)->bool {crate::paint_ffi::cp_press_opacity_active(v.to_bits()).unwrap()}
pub fn press_scale_active(v:f32)->bool {crate::paint_ffi::cp_press_scale_active(v.to_bits()).unwrap()}''')
    path.write_text(s+"use AnimEasing as E;\n"+word+entries+adapter("list"))
    target=dest.parent/"paint_abi"
    shutil.copytree(abi,target)
    # This binding is only linked into the disposable integration test
    # libraries. The host build script uses the uninstrumented bindings.
    def mark(match):
        name=match[1]
        return match[0]+r"""
    #[cfg(not(exact_core_no_std))]
    {
        static HIT: std::sync::Once=std::sync::Once::new();
        HIT.call_once(|| {
            use std::io::Write;
            if let Some(path)=std::env::var_os("CP_PAINT_TRACE") {
                let mut file=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
                file.write_all(b"NAME\n").unwrap();
            }
        });
    }""".replace("NAME",name)
    src=(target/"paint.rs").read_text()
    traced,n=re.subn(r"pub fn (cp_\w+)\(.*?LaserError::from_status\(st\)\?;",mark,src,flags=re.S)
    assert n==src.count("pub fn cp_") and n>0
    (target/"traced.rs").write_text(traced)

def integrated(work, rust, report):
    dest=work/"adapted"
    shutil.copytree(rust,dest,symlinks=True,ignore=shutil.ignore_patterns(".git","target","node_modules"))
    install(dest,work/"abi")
    results={}
    suites(work, "stock", rust, report, results)
    suites(work, "adapted", dest, report, results)
    conclude(report)

def conclude(report):
    failures=[(r["tree"],r["command"].split("-p ")[1].split()[0]) for r in report
              if (r["tree"]=="adapted" and not r["runtime_entries"]) or r["exit"] or not r["passed"] or r["failed"] or not r.get("matches_stock",True)]
    if failures: raise RuntimeError(f"Integration failures {failures}")

def suites(work, mode, cwd, report, results):
    env=os.environ.copy()
    # Do not let Cargo reuse stock build scripts, rlibs or test executables.
    env["CARGO_TARGET_DIR"]=str(work/(mode+"-target"))
    env["CARGO_PROFILE_TEST_DEBUG"]="0"
    env["PAINT_ABI"]=str(work/"paint_abi")
    if mode=="adapted":
        # Make libcppaint.a available to the host linker as well.
        env["LIBRARY_PATH"]=os.pathsep.join(filter(None,[env["PAINT_ABI"],env.get("LIBRARY_PATH")]))
    census=work/(mode+".tsv")
    env["EXACT_CORE_PLAN_CENSUS_OUTPUT"]=str(census)
    for package in ["exact-core-plan","exact-core-cost"]:
        cmd=["cargo","test","--offline","--locked","--no-fail-fast","-p",package,"--","--test-threads=2"]
        log=work/f"{mode}-{package}.log"
        trace=work/f"{mode}-{package}.calls"
        trace.write_text("")
        env["CP_PAINT_TRACE"]=str(trace)
        print(mode,package,flush=True)
        with log.open("w") as stream:
            proc=subprocess.run(cmd,cwd=cwd,env=env,stdout=stream,stderr=subprocess.STDOUT)
        output=log.read_text()
        counts=re.findall(r"^test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;",output,re.M)
        passed,failed,ignored=[sum(int(x[i]) for x in counts) for i in range(3)]
        named=Counter(re.findall(r"^test (.*?) \.\.\. (ok|FAILED|ignored)",output,re.M))
        row=dict(command=" ".join(cmd),tree=mode,target=mode+"-target",test_debug=env["CARGO_PROFILE_TEST_DEBUG"],exit=proc.returncode,passed=passed,failed=failed,ignored=ignored,
                 failures=[name for name,verdict in named if verdict=="FAILED"])
        if package=="exact-core-plan" and census.exists():
            row["census_sha256"]=hashlib.sha256(census.read_bytes()).hexdigest()
        if mode=="adapted":
            row["runtime_entries"]=sorted(set(trace.read_text().splitlines()))
            prior=results[package]
            row["matches_stock"]=(sorted(named.items()),row.get("census_sha256"))==(prior[0],prior[1])
        else:
            results[package]=(sorted(named.items()),row.get("census_sha256"))
        if proc.returncode or not passed or failed or not row.get("matches_stock",True):
            row["diagnostics"]=[line for line in output.splitlines() if line.startswith(("error","census differs"))][:10]

        report.append(row)
        print(row,flush=True)
