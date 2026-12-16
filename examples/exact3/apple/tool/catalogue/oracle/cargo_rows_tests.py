"""Use the pinned cargo_messages iterator to identify every accepted row."""
from pathlib import Path
import json,os,re,shutil,subprocess
from recipe_tests import literal

vectors=Path(__file__).resolve().parent/"cargo_rows_vectors.jsonl"


def inputs():
    for text in [""," ","\n","\r","\r\n","a\n","4","2\r","3\r\n","\n1","[\n1\n]","x\n\n3\na\n",
                 "null\nfalse\ntrue","[]\r\n  {} \t\n42\n","[]\r\r\n","5\n\r\n0\n","1 2\n3 4\n5",'"α"\n"\\u263A"',
                 "1.25e2\n-0\n1e999\n-18446744073709551616\n18446744073709551615",
                 '{"a":2,"a":4}\n{"r":null}\n',"{bad}\n[null]\nnull",'"\\n"\n"\\udc00"\n"x"',
                 'x\n 1 \r\n {}\r\nfalse \n\t["a"]\t\n\t',"\n\n1\r2\r\n7\r\n9\r", "[]\x00\n1","["*128+"]"*128+"\n0"]:
        yield text


def harvest(work,tree):
    src=(Path(os.environ["RUST_TREE"])/"apple/tool/src/build/catalogue.rs").read_text()
    start=src.index("pub(super) fn cargo_messages(")
    body=src[start:src.index("\n}",start)+2].replace("pub(super) ","")
    source='''use std::io::Read;
'''+body+'''
fn main(){
    let mut data=String::new();
    std::io::stdin().read_to_string(&mut data).unwrap();
    let mut observed=cargo_messages(&data);
    for row in data.lines(){
        if let Some(value)=cargo_messages(row).next(){
            assert_eq!(observed.next(),Some(value));
            let start=row.as_ptr() as usize-data.as_ptr() as usize;
            println!("{} {}",start,start+row.len());
        }
    }
    assert!(observed.next().is_none());
}
'''
    (work/"cargo_rows_reference.rs").write_text(source)
    env=dict(os.environ,CARGO_TARGET_DIR=str(work/"cargo"))
    subprocess.run(["cargo","build","--jobs","1","--locked","--offline","-p","serde_json"],env=env,cwd=tree,check=True)
    lib=work/"cargo/debug"
    search=[arg for d in sorted({p.parent for p in lib.rglob("*.rlib")}) for arg in ("-L","dependency="+str(d))]
    subprocess.run(["rustc","--edition=2021","cargo_rows_reference.rs",*search,
                    "--extern","serde_json="+str(lib/"libserde_json.rlib"),"-o","cargo_rows_reference"],cwd=work,check=True)
    rows=[]
    for text in inputs():
        reply=subprocess.check_output([work/"cargo_rows_reference"],input=text.encode(),cwd=work).decode()
        rows.append(json.dumps([text,[list(map(int,row.split())) for row in reply.splitlines()]]))
    return "".join(row+"\n" for row in rows)


def cases():
    for i,line in enumerate(vectors.read_text().splitlines()):
        text,rows=json.loads(line)
        raw=text.encode()
        code=[f"pub fn test_at_row_{i}() -> bool:","\tfacets fuel","\tvar cursor: FixedArray[u32,3]=fixed_new()",
              f"\tlet output={literal(raw)}"]
        for start,end in rows:
            after=raw.find(b"\n",end)
            pos=len(raw) if after<0 else after+1
            code.append("\tif at_cargo_row(output:,edit cursor: cursor.as_mut_slice())!=2: return false")
            code.append(f"\tif cursor[0]!={pos} or cursor[1]!={start} or cursor[2]!={end}: return false")
        code.append("\tif at_cargo_row(output:,edit cursor: cursor.as_mut_slice())!=1: return false")
        code.append(f"\treturn cursor[0]=={len(raw)} and at_cargo_row(output:,edit cursor: cursor.as_mut_slice())==1\n")
        yield "\n".join(code)
    yield '''pub fn test_at_cargo_row_invalid() -> bool:
	facets fuel
	var cursor: FixedArray[u32,3]=fixed_new()
	if at_cargo_row(output: b"1",edit cursor: cursor.as_mut_slice().take_mut(2))!=0: return false
	cursor[0]=2
	return at_cargo_row(output: b"1",edit cursor: cursor.as_mut_slice())==0
'''


def stage(folder):
    root=Path.cwd().parent
    folder.mkdir(exist_ok=True,parents=True)
    for name in ("radix","pull","text","number","fields","json"):
        p=root/"vendor/base"/(name+".lsrk")
        shutil.copyfile(p,folder/p.name)
    body=Path("cargo_rows.lsrk").read_text().replace("@export_abi\n","").replace("pub fn ","fn ")
    head='from "json.lsrk" import base_accept\n'
    tests=list(cases())
    (folder/"cargo_rows_test.lsrk").write_text(head+body+"\n"+"\n".join(tests))
    return len(tests)


def replay(folder,env,wasm):
    import native_report
    n=stage(folder)
    native_report.run(folder,env,"cargo_rows_test.lsrk",n)
    print("Cargo rows on all three arms",n,flush=True)
    if wasm:
        s=(folder/"cargo_rows_test.lsrk").read_text()
        (folder/"cargo_rows_wasm.lsrk").write_text(s.replace("pub fn test_","@export_abi\npub fn test_"))
        subprocess.run([env["LASER"],"build","cargo_rows_wasm.lsrk","--release","--lean","--target=wasm32","-o","cargo_rows.wasm"],cwd=folder,env=env,check=True)
        subprocess.run(["node",Path.cwd().parent/"oracle/wasm.js",folder/"cargo_rows.wasm",str(n)],env=env,check=True)
    return n
