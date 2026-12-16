"""Generate and compare text through the stock and substituted crates."""
from pathlib import Path
import json
import os
import re
import shutil
import sys
import hashlib
import runpy

folder=Path(__file__).resolve().parent
sys.path.insert(0,str(folder.parents[1]/"oracle"))
from run import run, scratch
from workspace import prepare
from integrate import flags_for
from runtime_calls import verify
import bridge

# These controls compile the same Rust entry with one named return skipped.
# The harness supplies the saved stock answer if that entry is skipped. A
# missing call must fail the audit even if the observed answer is correct.
hooks=r'''
fn audit_skip(name: &str) -> bool {
    static SKIP: std::sync::OnceLock<String>=std::sync::OnceLock::new();
    if SKIP.get_or_init(||std::env::var("AUDIT_SKIP").unwrap_or_default())!=name {return false;}
    std::fs::write("omitted",name).unwrap();
    true
}
fn audit_replace(name: &str) -> bool {
    static REPLACE: std::sync::OnceLock<String>=std::sync::OnceLock::new();
    if REPLACE.get_or_init(||std::env::var("AUDIT_REPLACE").unwrap_or_default())!=name {return false;}
    std::fs::write("replaced",name).unwrap();
    true
}
fn audit_seen(name:&str) {
    std::fs::write(std::path::Path::new("events").join(name),b"").unwrap();
}
'''

def instrument(binding,owner,entries,prefix="buffer_"):
    text=binding.read_text()
    if owner:
        pattern=r'(?ms)(^    pub fn r#(\w+)\([^\n]*\{\n)(.*?)(^    \})'
    else:
        pattern=r'(?ms)(^pub fn (te_\w+)\([^\n]*\{\n)(.*?)(^\})'
    wanted=set(entries)
    def replace(m):
        key=prefix+m[2] if owner else m[2]
        if key not in wanted: return m[0]
        wanted.remove(key)
        # Cancellation runs in Drop and must never unwind.
        skip='return Ok(false);' if 'cancel' in key or 'abandon' in key else 'std::panic::resume_unwind(Box::new("omitted"));'
        error="Error::Trap" if owner else "LaserError::OverflowTrap"
        return m[1]+f'''        if crate::audit_skip("{key}") {{ {skip} }}
        let answer=(||{{
{m[3]}
        }})();
        if answer.is_ok() && crate::audit_replace("{key}") {{ return Err({error}); }}
        static SEEN:std::sync::Once=std::sync::Once::new();
        if answer.is_ok() {{ SEEN.call_once(||crate::audit_seen("{key}")); }}
        answer
'''+m[4]
    body=re.sub(pattern,replace,text)
    assert not wanted,wanted
    binding.write_text(body+("\n"+hooks if prefix=="buffer_" else ""))

def build(linked,entries):
    root=prepare("generated_linked" if linked else "generated_stock")
    src=root/"text/engine/src"
    flags={}
    if linked:
        runpy.run_path(str(folder/"stage.py"))["stage"](src)
        owner=root/"itemize_owner/lib.rs"
        methods=["buffer_"+name for name in re.findall(r"pub fn r#(\w+)\(",owner.read_text())]
        assert methods
        instrument(owner,True,methods)
        for name in bridge.sessions:
            module=owner.parent/(name+".rs")
            prefix=name+"_"
            added=[prefix+m for m in re.findall(r"pub fn r#(\w+)\(",module.read_text())]
            assert added
            instrument(module,True,added,prefix)
            methods.extend(added)
        binding=scratch/"audit_engine.rs"
        orig=(scratch/"native/engine.rs").read_text()
        # Remove the lead's once-per-suite marker in this separate test build.
        binding.write_text(re.sub(r'    static FIRST: std::sync::Once = .*?;\n    FIRST.call_once\(.*?\n','',orig))
        instrument(binding,False,entries)
        entries.extend(methods)
        (scratch/"audit").mkdir(exist_ok=True)
        run("rustc","--crate-type=rlib","--crate-name","engine_k","--edition=2021","-O",
            "-L","native=.","-l","static=engine","audit_engine.rs","-o","audit/libengine_k.rlib")
        flags={k:v.replace("libengine_k.rlib","audit/libengine_k.rlib") for k,v in flags_for(True).items()}
    with (src/"lib.rs").open("a") as out:
        out.write("\npub mod generated {\n"+(folder/"generated.rs").read_text()+"\n}\n")
    log=run("cargo","build","--locked","--offline","--release","-p","exact-text","--message-format=json",
            cwd=root,env=dict(os.environ,CARGO_PROFILE_RELEASE_PANIC="unwind",**flags))
    paths=set()
    for line in log.splitlines():
        if not line.startswith("{"): continue
        row=json.loads(line)
        if row.get("reason")!="compiler-artifact": continue
        for f in row["filenames"]:
            p=Path(f)
            if p.suffix==".rlib":
                paths.add(p.parent)
                if row["target"]["name"]=="exact_text": lib=p
    return ["--extern","exact_text="+str(lib),"-L","native=.","-L","dependency=audit",
        *(a for p in sorted(paths) for a in ["-L","dependency="+str(p)])]

def compile_driver(args,kind,skip=""):
    name=skip or kind
    (scratch/(name+".rs")).write_text(f'''
fn main() {{
    let skip="{skip}";
    std::env::set_var("AUDIT_SKIP",skip);
    let count=std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let result=std::panic::catch_unwind(||exact_text::generated::compare(&std::env::var("AUDIT_FILE").unwrap_or("stock.bin".into()),{str(kind=="stock").lower()},count));
    if let Err(e)=result {{
        if skip.is_empty() || e.downcast_ref::<&str>()!=Some(&"omitted") {{
            std::panic::resume_unwind(e)
        }}
        // Simulate falling back to the untouched crate after an early return.
        let status=std::process::Command::new("./control_stock").arg(count.to_string())
            .env("AUDIT_FILE","fallback.bin").status().unwrap();
        assert!(status.success());
    }}
}}
''')
    run("rustc","--edition=2021",name+".rs",*args,"-o","control_"+name)
    return "./control_"+name

def check(n=1000000):
    entries=(folder/"native.txt").read_text().split()+(folder/"supplement.txt").read_text().split()
    stock=compile_driver(build(False,entries),"stock")
    args=build(True,entries)
    linked=compile_driver(args,"linked")
    events=scratch/"events"
    def reset():
        if events.exists(): shutil.rmtree(events)
        events.mkdir()
        (scratch/"replaced").unlink(missing_ok=True)
        (scratch/"omitted").unlink(missing_ok=True)
        (scratch/"fallback.bin").unlink(missing_ok=True)
    reset()
    run(stock,"32")
    run(linked,"32")
    names=lambda:{p.name for p in events.iterdir()}
    verify(set(entries),names())
    refused=[]
    replacements=[]
    for entry in entries:
        reset()
        exe=compile_driver(args,"linked",entry)
        run(exe,"32")
        assert (scratch/"omitted").read_text()==entry
        if "cancel" not in entry and "abandon" not in entry:
            assert (scratch/"fallback.bin").read_bytes()==(scratch/"stock.bin").read_bytes()
        try: verify({entry},names())
        except RuntimeError: refused.append(entry)
        else: raise AssertionError(entry)
        reset()
        proc=run(linked,"32",env=dict(os.environ,AUDIT_REPLACE=entry),probe=True)
        assert (scratch/"replaced").read_text()==entry
        if not any(k in entry for k in ("cancel","abandon")):
            assert proc.returncode,entry
        try: verify({entry},names())
        except RuntimeError: replacements.append(entry)
        else: raise AssertionError(entry)
    reset()
    count=str(n)
    for exe in (stock,linked):
        log=run(exe,count)
        measured=int(re.search(r'^compared (\d+)$',log,re.M)[1])
        assert measured==n
    verify(set(entries),names())
    with (scratch/"stock.bin").open("rb") as f:
        digest=hashlib.sha256()
        for data in iter(lambda:f.read(1048576),b""): digest.update(data)
    result=dict(panic="unwind",samples=measured,seed="5ca1ab1e",sha256=digest.hexdigest(),bypasses_refused=refused,replacements_refused=replacements)
    print("generated",result,flush=True)
    return result

if __name__=="__main__": check()
