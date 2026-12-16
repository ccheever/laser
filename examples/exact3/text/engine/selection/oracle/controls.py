"""Replay one real caller per binding with a refusal before entering K."""
import os
from pathlib import Path
import re
from run import run,scratch
from integrate import flags_for

folder=Path(__file__).parent
def check():
    dest=scratch/"controls"
    dest.mkdir(exist_ok=True)
    names=set((folder/"native.txt").read_text().split())|{"lu_fits","te_hidden_piece","te_selection_switch_queue"}
    actual=set()
    for crate,lib,path,prefix,error in [
        ("engine_k","engine","native/engine.rs","","LaserError::ContractViolation"),
        ("te_selection","te_selection","te_selection/te_selection.rs","te_selection_","Error::Refused"),
        ("te_payload","te_payload","te_payload/te_payload.rs","te_payload_","Error::Refused"),
    ]:
        def inject(m):
            key=prefix+m[2]
            if key not in names: return m[1]
            actual.add(key)
            return m[1]+'''
        static CONTROL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if *CONTROL.get_or_init(|| {
            eprintln!("TE_CONTROL '''+key+''' {}", std::thread::current().name().unwrap_or("main"));
            std::env::var("TE_SKIP").as_deref()==Ok("'''+key+'''")
        }) { return Err('''+error+'''); }
'''
        source=(scratch/path).read_text()
        source=re.sub(r'(?m)(^\s*pub fn (?:r#)?(\w+)\([^\n]+\{\n)',inject,source)
        file=dest/(crate+".rs")
        file.write_text(source)
        run("rustc","--edition=2021","--crate-name",crate,"--crate-type=rlib","-O","-L","native=.",
            "-l","static="+lib,file,"-o",dest/("lib"+crate+".rlib"))
    assert names==actual,names-actual
    callers={}
    def record(exe,log):
        for key,test in re.findall(r"TE_CONTROL (\w+) ([^\s]+)",log):
            callers.setdefault(key,(exe,test))
    env=dict(os.environ)
    env.pop("TE_SKIP",None)
    flags=flags_for(True)["RUSTFLAGS"].replace("engine_k="+str(scratch),"engine_k="+str(dest))
    flags=flags.replace("-L dependency="+str(scratch),"-L dependency="+str(dest))
    flags+=" --extern te_selection="+str(dest/"libte_selection.rlib")
    flags+=" --extern te_payload="+str(dest/"libte_payload.rlib")
    env.update(RUSTFLAGS=flags,RUSTDOCFLAGS=flags)
    root=scratch/"integrated"
    path=root/"text/engine/src/lines/hyphen.rs"
    original=path.read_bytes()
    try:
        path.write_bytes(original+(scratch/"private.rs").read_bytes())
        log=run("cargo","test","--offline","--locked","-p","exact-text","--lib","--tests",
                "--","--nocapture","--test-threads=1",cwd=root,env=env)
        chunks=re.split(r"(?m)^\s*Running .*? \(([^\n]+)\)\n",log)
        for exe,body in zip(chunks[1::2],chunks[2::2]):
            record(Path(exe),body)
    finally:
        path.write_bytes(original)
    (dest/"store.rs").write_bytes((folder/"store.rs").read_bytes())
    (dest/"choices.bin").write_bytes((scratch/"choices.bin").read_bytes())
    exe=dest/"probe"
    run("rustc","--edition=2021","--extern","te_selection="+str(dest/"libte_selection.rlib"),
        "-L","native=.",dest/"store.rs","-o",exe)
    record(exe,run(exe))
    assert names==set(callers),names-set(callers)
    refused={}
    for key,(target,test) in sorted(callers.items()):
        args=[] if target==exe else [test,"--exact","--nocapture"]
        result=run(target,*args,cwd=root/"text/engine",env=dict(env,TE_SKIP=key),probe=True)
        assert result.returncode and "TE_CONTROL "+key+" " in result.stdout and (
            "ContractViolation" in result.stdout or "Refused" in result.stdout), (key,result.stdout[-700:])
        refused[key]=test
    print(len(refused),"adapter early returns refused",flush=True)
    return refused

if __name__=="__main__": check()
