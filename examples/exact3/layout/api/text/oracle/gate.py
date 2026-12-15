import os, json, platform, subprocess, sys
from pathlib import Path
from hashlib import sha256

HERE = Path.cwd()
API = HERE.parent
OUT = Path(os.environ["TMPDIR"]).resolve()
RUST = Path(os.environ.get("RUST_TREE", ".")).resolve()
LASER = os.environ["LASER"]
pin = Path(os.environ["KPORT"])/"compiler-pin" if "KPORT" in os.environ else HERE/"oracle/compiler-pin"
e = dict(exact3_pin="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f", compiler_pin=pin.read_text().strip(),
         host=platform.platform(), passed=False)
sys.path.insert(0,str(API/"oracle"))
from run import SOURCES
os.chdir(HERE)

def run(*cmd,cwd=HERE,env=None):
    return subprocess.check_output(cmd,text=True,cwd=cwd,env=env)

def join():
    sources = [API/p for p in SOURCES] + [HERE/p for p in Path("SOURCES").read_text().splitlines()]
    return "\n".join(p.read_text() for p in sources)+"\n"

def rust(work=RUST, env=None):
    data = run("cargo","build","--offline","--locked","--release","-p","exact-layout",
               "--message-format=json", cwd=work,env=env)
    lib = next(Path(f) for d in map(json.loads,data.splitlines()) if d["reason"]=="compiler-artifact"
               and d["target"]["name"]=="exact_layout" for f in d["filenames"] if f.endswith(".rlib"))
    return ["--edition=2024","-Copt-level=3","-Cpanic=abort","--extern",f"exact_layout={lib}",
            *[f"-Ldependency={Path(f).parent}" for d in map(json.loads,data.splitlines()) for f in d.get("filenames",[]) if f.endswith(".rlib")]]

def vectors():
    fixture=OUT/"fixture.rs"
    text=(RUST/"layout/api/tests/line_records.rs").read_text()
    fixture.write_text(text.split("fn glyph(")[0].replace("#[test]\nfn ","pub fn ")
                       .replace("line.encode_into","super::capture(line); line.encode_into"))
    os.environ["LINE_FIXTURE"]=str(fixture)
    run("rustc",*rust(),HERE/"oracle/check.rs","-o",OUT/"make",cwd=RUST)
    return run(OUT/"make")

def literal(data):
    return 'b"'+''.join(chr(92)+f'x{x:02x}' for x in data)+'"'

def words(row):
    return literal(b''.join(x.to_bytes(4,"little") for x in row))

def replay(data):
    src=Path("oracle/replay.lsrk").read_text()
    for i,line in enumerate(data.splitlines()):
        if line.startswith("[["):
            v,text,result=json.loads(line)
            src+=f"\npub fn test_la_text_shape_{i}() -> bool:\n\treturn la_text_replay(raw: {words(v)}, text: {literal(text)}, expect: {words(result)})\n"
            continue
        args=", ".join(f"{k}: {v}" for k,v in zip(["x","y","height","used","a","b","w","h"],json.loads(line),strict=True))
        src+=f"\npub fn test_la_text_bounds_{i}() -> bool:\n\treturn la_text_bounds({args})\n"
    return src

def test(source):
    path=OUT/"replay.lsrk"
    path.write_text(source)
    result=json.loads(run(LASER,"test",path,"--json"))
    assert result["ok"] and result["passed"]==source.count("pub fn test_")
    assert set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    print(result)
    return {k:result[k] for k in ("passed","failed","arms")}

def binding():
    lib=OUT/"libtext_k.rlib"
    run("rustc","--edition=2024","--crate-type=rlib","--crate-name=text_k","-Copt-level=3",
        OUT/"text.rs",f"-Lnative={OUT}","-lstatic=text","-o",lib,cwd=RUST)
    return [f"-Ldependency={OUT}",f"--extern=text_k={lib}"]

def main():
    source=join()+Path("oracle/shape_abi.lsrk").read_text()
    path=OUT/"text.lsrk"
    path.write_text(source)
    e["joined_sha256"]=sha256(source.encode()).hexdigest()
    e["rung1"]=dict(commands=["laser verify text.lsrk --target={native64,wasm32} --lean --json",
        "laser build text.lsrk --release --lean --target=native64 --emit-abi . --static-lib libtext.a",
        "laser build text.lsrk --release --lean --target=wasm32 -o text.wasm"])
    for target,flags in [("native64",["--emit-abi",OUT,"--static-lib",OUT/"libtext.a"]),("wasm32",["-o",OUT/"text.wasm"])]:
        obj=json.loads(run(LASER,"verify",path,"--target="+target,"--lean","--json"))
        assert obj["ok"] and obj["lean_certify_ok"]
        a,n=obj["lean_approved_sites"],obj["lean_total_sites"]
        e["rung1"][target]=dict(approved=a,total=n,residual=n-a)
        run(LASER,"build",path,"--release","--lean","--target="+target,*flags)
    if "build" in sys.argv: return
    if "bench" in sys.argv:
        flags=binding()
        run("rustc",*rust(),*flags,HERE/"oracle/bench.rs","-o",OUT/"bench",cwd=RUST)
        print(run(OUT/"bench"),end="")
        return
    data=vectors()
    assert data==Path("oracle/vectors.jsonl").read_text()
    suite=replay(data)
    e["rung2"]=dict(commands=["cargo build --offline --locked --release -p exact-layout",
        "rustc -Copt-level=3 --extern exact_layout=<rlib> oracle/check.rs -o make && ./make",
        "laser test replay.lsrk --json","laser test mutation.lsrk"],
        cases=len(data.splitlines()),test=test(source+suite))
    from seeds import mutate
    seeds=mutate(source,suite,LASER,OUT,{})
    e["rung2"]["mutations"]=seeds
    e["rung2"]["mutations_rejected"]=len(seeds)
    e["passed"]=True

if __name__=="__main__":
    try: main()
    finally:
        if len(sys.argv)==1:
            Path("evidence.json").write_text(json.dumps(e,indent=2)+"\n")
