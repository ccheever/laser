"""Compare hourly routing and private/keyed stamp decisions with the original bodies."""
import json
import os
from pathlib import Path
import subprocess
import tempfile
from recipe_tests import literal

vectors=Path(__file__).resolve().parent/"tier_vectors.jsonl"


def harvest(work):
    text=(Path(os.environ["RUST_TREE"])/"apple/tool/src/build/catalogue.rs").read_text()
    def function(sig):
        at=text.index(sig)
        return text[at:text.index("\n}",at)+2]+"\n"
    read=text.index("    fn read(&self, simulator: bool)")
    method=text[read:text.index("\n    }",read)+6]
    src="""use std::{fs,path::{Path,PathBuf}};
struct Failure;
impl Failure { fn environment(s:String)->String{s} }
type Result<T> = std::result::Result<T,String>;
const PRIVATE_STAMP:&str="private";
mod catalogue {
use super::*;
"""+ "".join(function(sig) for sig in ["fn reads(", "fn names(", "pub(super) fn declared(",
    "fn tier_prebuilt(", "fn verify(", "fn private_prebuilt("])+r'''
mod route {
    use super::{Result,Path,PathBuf,names,declared,reads,tier_prebuilt,Failure};
    mod store {
        pub struct Store;
        impl Store { pub fn machine() {} }
    }
    struct Catalogue;
    impl Catalogue {
        fn load(_:bool)->Result<Self> {Ok(Self)}
        fn read(&self,_:bool)->Result<PathBuf> {Ok("keyed".into())}
    }
    fn private_prebuilt(_:&Path)->Result<Option<PathBuf>> { Ok(Some("private".into())) }
    fn publish(_:bool,_:Catalogue,p:Option<&Path>,_:fn())->Result<PathBuf>{
        Ok(if p.is_some() {"handoff"} else {"publish"}.into())
    }
''' + function("pub(super) fn read(simulator:")+function("pub(crate) fn prepare(simulator:")+r'''
}
struct Snapshot;
impl Snapshot {fn verify(&self)->Result<()>{Ok(())}}
struct Inputs {bypass:Option<&'static str>,snapshot:Snapshot}
struct Catalogue {inputs:Inputs,key:String,directory:PathBuf}
impl Catalogue {
''' + method + r'''
}
pub fn run() {
    use std::os::unix::ffi::OsStrExt;
    use std::io::Write;
    let args=std::env::args().collect::<Vec<_>>();
    let sim=args[2]=="1";
    let dir=Path::new("fixture");
    let result:Result<PathBuf>=match args[1].as_str() {
        "reads"=>Ok(if reads(std::env::var("EXACT_HOURLY_PUBLISHES").ok().as_deref(),declared(names(sim).2),names(sim).2) {"y"} else {"n"}.into()),
        "read"=>route::read(sim),
        "prepare"=>route::prepare(sim),
        "tier"=>Ok(tier_prebuilt(sim).unwrap_or_default()),
        "private"=>private_prebuilt(dir).map(|v|v.unwrap_or_default()),
        "verify"=>verify(dir,sim,&args[3]).map(|_|dir.to_owned()),
        "stamp"=>Ok(dir.join("stamp")),
        "bypass"=>Catalogue {inputs:Inputs {bypass:Some("unknown"),snapshot:Snapshot},
                             key:String::new(),directory:dir.to_owned()}.read(sim),
        _=>unreachable!(),
    };
    let mut out=std::io::stdout().lock();
    match result {
        Ok(p)=>{out.write_all(b"+").unwrap();out.write_all(p.as_os_str().as_bytes()).unwrap();}
        Err(e)=>{out.write_all(b"-").unwrap();out.write_all(e.as_bytes()).unwrap();}
    }
}
}
fn main(){catalogue::run()}
'''
    (work/"tier_reference.rs").write_text(src)
    subprocess.run(["rustc","--edition=2021","tier_reference.rs","-o","tier_reference"],cwd=work,check=True)
    rows=[]
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        folder=Path(tmp)
        env=os.environb.copy()
        def run(kind,sim,key=""):
            return subprocess.check_output([work/"tier_reference",kind,str(int(sim)),key],cwd=folder,env=env)
        for sim in (False,True):
            resource=b"cache:apple-simulator" if sim else b"cache:apple-device"
            env[b"EXACT_HOURLY_PRODUCTS"]=b"/run/row/products"
            for pub in [None,b"",b"cache:apple-device",b"cache:apple-simulator",b"another",b"\xff",
                        resource+b"-",resource[:-1],resource[:-1]+b"X"]:
                if pub is None:
                    env.pop(b"EXACT_HOURLY_PUBLISHES",None)
                else:
                    env[b"EXACT_HOURLY_PUBLISHES"]=pub
                for declared in (False,True):
                    env[b"EXACT_HOURLY_PREBUILT"]=resource if declared else b""
                    answers=[run(kind,sim).hex() for kind in ("reads","read","prepare")]
                    rows.append(["choose",sim,None if pub is None else pub.hex(),declared,resource.hex(),answers])
            for products in [b"",b"relative/a/b",b"//",b"/",b"/a",b"/a/b",b"/a/.",b"/a/..",
                    b"/run//a/./b///",b"/\xff/a/b",b"/a/b/c",b"///a//b",b"/a/../b/c"]:
                env[b"EXACT_HOURLY_PRODUCTS"]=products
                rows.append(["tier",sim,products.hex(),run("tier",sim).hex()])
            rows.append(["bypass",sim,run("bypass",sim).hex()])
            for mode,stamp in [("absent",None),("file",None),("symlink",None),("dir",None),
                       ("dir",b""),("dir",b"inputs"),("dir",b"inputz"),("dir",b"private"),
                       ("dir",b"privatE"),("dir",b"private\n"),("dir",b"\xff")]:
                with tempfile.TemporaryDirectory(dir=folder) as scratch:
                    full=folder/"fixture"
                    if mode=="dir":
                        full.mkdir()
                        if stamp is not None:(full/"stamp").write_bytes(stamp)
                    elif mode=="file":full.write_text("fixture")
                    elif mode=="symlink":
                        (Path(scratch)/"stamp").write_text("private")
                        full.symlink_to(scratch)
                    for key in ["inputs",""]:
                        for kind in ["verify","private"]:
                            if kind=="private" and (sim or key==""):continue
                            rows.append(["stamp",sim,kind=="private",mode,key,None if stamp is None else stamp.hex(),
                                         run(kind,sim,key).hex(),run("stamp",sim).hex()])
                    if full.is_symlink() or full.is_file():full.unlink()
                    elif full.exists():
                        (full/"stamp").unlink(missing_ok=True)
                        full.rmdir()
    return "".join(json.dumps(r)+"\n" for r in rows)


def bytes_result(lines,call,want):
    n=len(want)
    lines.extend([f"\tfor size in 0..<{n+1}:",
                  "\t\tdst[size]=91",
                  f"\t\tif {call}, edit dst: dst.as_mut_slice().take_mut(size))!={n} or dst[size]!=91: return false",
                  f"\tif not dst.as_slice().eq_at(0,{literal(want)}): return false"])


def cases():
    def b(x):return str(x).lower()
    for i,line in enumerate(vectors.read_text().splitlines()):
        kind,sim,*row=json.loads(line)
        lines=[f"pub fn test_at_tier_{i}() -> bool:","\tfacets fuel","\tvar dst: FixedArray[u8,256]=fixed_new()"]
        if kind=="choose":
            pub,declared,resource,answers=row
            raw=bytes.fromhex(pub or "")
            try:
                raw.decode()
                readable=pub is not None
            except UnicodeDecodeError:
                readable=False
            reads,read,prepare=[bytes.fromhex(h) for h in answers]
            lines.append(f"\tlet publishes={literal(raw)}")
            lines.append(f"\tif at_catalogue_reads(present: {b(readable)}, publishes:, declared: {b(declared)}, resource: {literal(bytes.fromhex(resource))})!={b(reads==b'+y')}: return false")
            for morning,answer in [(False,read),(True,prepare)]:
                code=5 if answer.startswith(b"-") else {b"+keyed":1,b"+private":2,b"+publish":3,b"+handoff":4}[answer]
                lines.append(f"\tif at_catalogue_prepare(prepare: {b(morning)}, simulator: {b(sim)}, declared: {b(declared)}, present: {b(pub is not None)}, publishes:)!={code}: return false")
            if read.startswith(b"-"):
                assert prepare==read
                bytes_result(lines,f'at_catalogue_tier_error(issue: 1, simulator: {b(sim)}, text: b""',read[1:])
        if kind=="tier":
            products,answer=[bytes.fromhex(h) for h in row]
            assert answer[0]==43
            bytes_result(lines,f"at_catalogue_tier(products: {literal(products)}, simulator: {b(sim)}",answer[1:])
        if kind=="bypass":
            answer=bytes.fromhex(row[0])
            assert answer[0]==45
            bytes_result(lines,f'at_catalogue_tier_error(issue: 4, simulator: {b(sim)}, text: b"unknown"',answer[1:])
        if kind=="stamp":
            private,mode,key,stamp,answer,stamp_path=row
            answer=bytes.fromhex(answer)
            code=5 if answer[0]==45 else 4 if len(answer)==1 else 3
            stamp_bytes=bytes.fromhex(stamp or "")
            def check(phase,ok,missing,expected):
                lines.append(f"\tif at_catalogue_verify(phase: {phase}, private: {b(private)}, ok: {b(ok)}, missing: {b(missing)}, stamp: {literal(stamp_bytes)}, expected: {literal(key.encode())})!={expected}: return false")
            check(0,False,False,1)
            check(1,mode=="dir",mode=="absent",2 if mode=="dir" else code)
            if mode=="dir":
                check(2,stamp is not None,False,code)
                bytes_result(lines,'at_catalogue_stamp_path(directory: b"fixture"',bytes.fromhex(stamp_path)[1:])
            if code==5:
                arg=b"fixture" if private else key.encode()
                bytes_result(lines,f"at_catalogue_tier_error(issue: {2 if private else 3}, simulator: {b(sim)}, text: {literal(arg)}",answer[1:])
        if not any("dst:" in s for s in lines[3:]):
            del lines[2]
        lines.append("\treturn true\n")
        yield "\n".join(lines)
    yield '''pub fn test_at_tier_invalid() -> bool:
	facets fuel
	var dst: FixedArray[u8,4]=fixed_new()
	if at_catalogue_verify(phase: 3, private: false, ok: true, missing: false, stamp: b"", expected: b"")!=6: return false
	return at_catalogue_tier_error(issue: 0, simulator: true, text: b"", edit dst: dst.as_mut_slice())==0
'''
