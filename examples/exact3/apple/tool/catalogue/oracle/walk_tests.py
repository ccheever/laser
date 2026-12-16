"""Record covered paths, rejected inputs and descent order from check_path."""
import json
import os
from pathlib import Path
import subprocess
import tempfile
from recipe_tests import literal

vectors=Path(__file__).resolve().parent/"walk_vectors.jsonl"


def harvest(work):
    text=(Path(os.environ["RUST_TREE"])/"apple/tool/src/build/catalogue_audit.rs").read_text()
    def body(name):
        start=text.index(name)
        return text[start:text.index("\n}",start)+2]
    source="""use std::{fs,path::{Path,PathBuf}};
type Result<T> = std::result::Result<T,Box<dyn std::error::Error>>;
mod audit {
use super::*;
""" + body("pub(super) fn normalize(") + "\n" + body("fn check_path(") + r'''
pub(super) fn run() {
    let args=std::env::args().collect::<Vec<_>>();
    let outcome=check_path(Path::new("root"),Path::new("build"),&|p|{
        println!("{} {} {}",p.display(),p.is_dir(),p.is_symlink());
        p==Path::new(&args[1])
    });
    println!("#{}",outcome.err().map(|e|e.to_string()).unwrap_or_default());
}
}
fn main(){audit::run()}
'''
    (work/"walk_reference.rs").write_text(source)
    subprocess.run(["rustc","--edition=2021","walk_reference.rs","-o","walk_reference"],cwd=work,check=True)
    rows=[]
    for depth in (0,1,2,8):
        for mode in ("covered","missing","empty","symlink","early"):
            with tempfile.TemporaryDirectory(dir=work) as tmp:
                top=Path(tmp)
                leaf=Path("root")/Path(*["a"]*depth)
                target=top/leaf
                target.parent.mkdir(parents=True,exist_ok=True)
                if mode=="symlink":
                    (top/"outside").mkdir()
                    target.symlink_to(top/"outside")
                elif mode=="empty":
                    target.mkdir()
                else:
                    target.write_text("x")
                cover={"early":"root","covered":str(leaf)}.get(mode,"none")
                lines=subprocess.check_output([work/"walk_reference",cover],cwd=tmp,text=True).splitlines()
                error=lines.pop()[1:]
                seen=[]
                for line in lines:
                    name,directory,link=line.split()
                    seen.append([name,directory=="true",link=="true",cover==name])
                rows.append(json.dumps(dict(seen=seen,error=error)))
    return "".join(line+"\n" for line in rows)


def args(phase,status,path=b"",limit="depth.as_mut_slice()"):
    name=literal(path)
    return (f"at_audit_walk(phase: {phase}, result: {status}, path: {name}, normalized: {name}, "
            f'build: b"build", observed: b"", edit depth: {limit})')


def cases():
    for i,line in enumerate(vectors.read_text().splitlines()):
        row=json.loads(line)
        body=[f"pub fn test_at_walk_{i}() -> bool:", "\tfacets fuel",
              "\tvar depth: FixedArray[u32,1]=fixed_new()"]
        n=0
        def step(phase,status,code,path=b""):
            body.append(f"\tif {args(phase,status,path)}!={code} or depth[0]!={n}: return false")
        step(0,0,20)
        for j,(name,directory,link,covered) in enumerate(row["seen"]):
            p=name.encode()
            if j:
                step(21,2,20)
            step(20,1,2,p)
            if covered:
                step(2,1,21 if n else 7,p)
                break
            step(2,0,4,p)
            if not directory:
                assert row["error"]=="Cargo read unkeyed input "+name
                step(4,0,11,p)
                break
            step(4,1,5,p)
            if link:
                assert row["error"]=="Cargo read unkeyed input "+name
                step(5,1,11,p)
                break
            step(5,0,8,p)
            n+=1
            step(8,1,21,p)
        if not row["error"]:
            while n:
                step(21,1,22)
                n-=1
                step(22,1,21 if n else 7)
        body.append("\treturn true\n")
        yield "\n".join(body)
    # Primitive failures and invalid requests cannot depend on the
    # host's privileges or directory iteration order.
    for i,(phase,status,n,code) in enumerate([
        (0,0,1,13),(8,0,0,15),(8,0,2,15),(8,1,4294967295,13),(8,2,0,13),
        (21,0,0,13),(21,0,1,16),(21,1,0,13),(21,2,0,13),(21,3,1,13),
        (22,1,0,13),(6,1,0,13),(19,1,0,13),(23,0,0,13),(4294967295,0,0,13),
        (1,0,1,10),(1,1,1,2),(2,2,0,13),(3,0,1,4),(3,1,1,4),
        (4,2,1,13),(5,1,1,11),(2,1,3,21),(2,1,0,7),(20,1,1,2)
    ]):
        yield f"""pub fn test_at_walk_control_{i}() -> bool:
	facets fuel
	var depth: FixedArray[u32,1]=fixed_new()
	depth[0]={n}
	return {args(phase,status)}=={code} and depth[0]=={n}
"""
    call=args(0,0,limit="depth.as_mut_slice().take_mut(0)")
    yield f"""pub fn test_at_walk_no_depth() -> bool:
	facets fuel
	var depth: FixedArray[u32,1]=fixed_new()
	return {call}==13
"""
