"""Replay real canonicalization, path and read outcomes from the pinned audit."""
import json
import os
import subprocess
import tempfile
from pathlib import Path
from recipe_tests import literal

vectors=Path(__file__).resolve().parent/"visit_vectors.jsonl"


def harvest(work):
    rust=Path(os.environ["RUST_TREE"])/"apple/tool/src/build/catalogue_audit.rs"
    text=rust.read_text()
    def body(name):
        start=text.index(name)
        return text[start:text.index("\n}",start)+2]
    source="""use std::{fs,path::{Path,PathBuf}};
type Result<T> = std::result::Result<T,Box<dyn std::error::Error>>;
mod audit {
use super::*;
""" + body("pub(super) fn normalize(") + "\n" + body("fn read_record(") + "\n" + body("fn check_path(") + r'''
pub(super) fn run() {
    let root=fs::canonicalize(".").unwrap();
    let build=root.join("build");
    let args=std::env::args().collect::<Vec<_>>();
    let path=root.join(&args[1]);
    let normalized=normalize(&path);
    let covers=args[2]=="yes";
    let result=if args[3]=="record" {
        read_record(&path,&build).map(|_|())
    } else {
        check_path(&path,&build,&|_| covers)
    };
    let mut fields=vec![path.display().to_string(),normalized.display().to_string(),build.display().to_string()];
    for p in [&path,&normalized] {
        fields.push(p.canonicalize().map(|x| x.display().to_string()).unwrap_or_default());
    }
    fields.push(result.err().map(|e| e.to_string()).unwrap_or_default());
    for f in fields {
        println!("{}",f.replace(root.to_str().unwrap(),"/test"));
    }
    println!("{} {}", normalized.is_dir(),normalized.is_symlink());
}
}
fn main() {audit::run()}
'''
    (work/"visit_reference.rs").write_text(source)
    subprocess.run(["rustc","--edition=2021","visit_reference.rs","-o","visit_reference"],
                   cwd=work,check=True)
    rows=[]
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        folder=Path(tmp)
        for name in ["build","empty","outside","builder"]:
            (folder/name).mkdir()
        for name in ["input","build/data","builder/data","outside/data","..x"]:
            (folder/name).write_text("contents")
        (folder/"build/link").symlink_to("../outside/data")
        (folder/"build/back").symlink_to("../empty")
        (folder/"link").symlink_to("empty")
        (folder/"escape").symlink_to("outside/data")
        (folder/"back_in").symlink_to("build/data")
        (folder/"broken").symlink_to("missing")
        for name in ["input","build/data","builder/data","outside/data","build/link","build/back",
                     "build/missing","missing","empty","link","escape","back_in","broken","..x","empty/../input",
                     "missing/../input","./empty//../build/data","build//./data","empty/./","build"]:
            for mode,covered in [("path","no"),("path","yes"),("record","no")]:
                fields=subprocess.check_output([work/"visit_reference",name,covered,mode],cwd=folder,text=True).splitlines()
                raw,norm,build,original,target,error,flags=fields
                directory,link=[x=="true" for x in flags.split()]
                rows.append([raw,norm,build,original,target,covered=="yes",directory,link,mode,error])
    return "".join(json.dumps(row)+"\n" for row in rows)


def visit(phase, raw, norm, build, observed, ok):
    args=", ".join(k+": "+literal(v.encode()) for k,v in zip(("path","normalized","build","observed"),(raw,norm,build,observed)))
    return f"at_audit_visit(phase: {phase}, {args}, ok: {str(ok).lower()})"


def issue(code, display, error, expected):
    want=expected.encode()
    n=len(want)
    call=f"at_audit_issue(code: {code}, display: {literal(display.encode())}, error: {literal(error.encode())}, edit dst: dst.as_mut_slice()"
    return [f"\tvar dst: FixedArray[u8,{n+1}]=fixed_new()","\tdst[0]=42",f"\tdst[{n}]=43",
            f"\tif {call}.take_mut({n-1}))!={n} or dst[0]!=42: return false",
            f"\tif {call}.take_mut({n}))!={n} or dst[{n}]!=43: return false",
            f"\treturn dst.as_slice().eq_at(0,{literal(want)})\n"]


def cases():
    for i,line in enumerate(vectors.read_text().splitlines()):
        raw,norm,build,original,target,covered,directory,link,mode,error=json.loads(line)
        b=[f"pub fn test_at_audit_visit_{i}() -> bool:","\tfacets fuel"]
        if mode=="record":
            b.append("\tlet code="+visit(6,raw,norm,build,original,bool(original)))
            expected=9 if not error else 12
            if error.startswith("read Cargo record "): expected=9
        else:
            b.append("\tvar code="+visit(0,raw,norm,build,"",False))
            for phase,observed,ok in [(1,original,bool(original)),(2,"",covered),(3,target,bool(target)),
                                      (4,"",directory),(5,"",link)]:
                b.append(f"\tif code=={phase}: code="+visit(phase,raw,norm,build,observed,ok))
            expected=7
            if error: expected=10 if "unresolved" in error else 11
            elif directory and not covered and not norm.startswith(build): expected=8
        b.append(f"\tif code!={expected}: return false")
        if error and expected!=9:
            b.extend(issue(expected,norm if expected==11 else raw,"",error))
        elif error:
            b.extend(issue(14,raw,error.split(": ",1)[1],error))
        else:
            b.append("\treturn true\n")
        yield "\n".join(b)
    # Check request ordering, including the short-circuit cases that a
    # final Rust verdict alone would not distinguish.
    checks=[(0,"..","","","",False,1),(0,"x/./","","","",False,2),
            (0,"../x","","","",False,1),(0,"a/x.","","","",False,2),
            (1,"","a","","a/b",True,10),(1,"","a","","a",False,10),
            (2,"","a","a","",True,7),(2,"","a","a","",False,3),(2,"","ab","a","",False,4),
            (3,"","","a","a/b",False,4),(4,"","","","",True,5),
            (5,"","","","",False,8),(6,"","","a","a",False,12),
            (7,"","","","",False,13),(4294967295,"","","","",False,13)]
    for i,(*args,want) in enumerate(checks):
        yield f"pub fn test_at_audit_request_{i}() -> bool:\n\tfacets fuel\n\treturn {visit(*args)}=={want}\n"
    for code,msg in [(14,"read Cargo record x: E"),(15,"read Cargo input directory x: E"),
                     (16,"read Cargo input directory: E")]:
        yield "\n".join([f"pub fn test_at_audit_issue_{code}() -> bool:","\tfacets fuel"]+issue(code,"x","E",msg))
    yield '''pub fn test_at_bad_audit_issue() -> bool:
	facets fuel
	var dst: FixedArray[u8,1]=fixed_new()
	return at_audit_issue(code: 13, display: b"", error: b"", edit dst: dst.as_mut_slice())==0
'''
