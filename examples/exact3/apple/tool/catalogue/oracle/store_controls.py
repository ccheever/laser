"""Run identical filesystem observations on the original and the actual store adapter.

The generated bridge in the private probe alone supports a skipped call
or a changed return. No test or library used by Cargo's suite is patched.
"""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

import store_overlay


def instrument(source):
    entries=[]
    def wrap(m):
        name,args,kind=m.groups()
        entries.append(name)
        fields=", ".join(arg.split(":")[0].strip() for arg in args.split(","))
        bad={"at_store_release":"u32::MAX","at_store_io":"1"}.get(name,
            "false" if kind=="bool" else "0")
        return f'''pub fn {name}({args}) -> Result<{kind}, LaserError> {{
    let mode=std::env::var("AT_STORE_CONTROL").unwrap_or_default();
    if mode=="skip:{name}" {{
        eprintln!("@control {{mode}}");
        return Ok({bad})
    }}
    let result=real_{name}({fields})?;
    if mode=="replace:{name}" {{
        eprintln!("@control {{mode}}");
        return Ok({bad})
    }}
    Ok(result)
}}
fn real_{name}({args}) -> Result<{kind}, LaserError> {{'''
    output=re.sub(r"^pub fn (at_store_\w+)\((.*?)\) -> Result<(\w+), LaserError> \{",wrap,source,flags=re.M)
    assert len(entries)==len(set(entries)) and len(entries)>=19
    assert set(entries)==set(re.findall(r"^pub fn (at_store_\w+)\(",source,re.M))
    return output,entries


def probe(work,tree):
    name="at_store_observe"
    examples=tree/"apple/tool/examples"
    examples.mkdir(exist_ok=True)
    rust=tree/"apple/tool/src/build"
    original=(rust/"catalogue_store.rs").read_text()
    assert original==(Path(os.environ["RUST_TREE"])/"apple/tool/src/build/catalogue_store.rs").read_text()
    prebuilt=(rust/"prebuilt.rs").read_text()
    start=prebuilt.index("pub(super) struct Building(")
    guard=prebuilt[start:prebuilt.index("\n}",start)+2]
    stock='mod prebuilt { use super::*;\n'+guard+'\n}\nmod store {\n'+original
    guard=original[original.index("if name.len()"):original.index("            let path = entry.path()")]
    start=original.index("        let key = entry\n")
    conversion=original[start:original.index("        fs::write(pending",start)]
    start=original.index('format!("{key}',start)
    encoding=original[start:original.index(")?;",start)]
    stock+='\npub(super) fn record(entry:&Path,checksum:&str)->io::Result<String> {\n'+conversion+'Ok('+encoding+')\n}\n'
    stock+='\npub(super) fn matches_entry(name:&str)->bool {let name=std::ffi::OsStr::new(name);'+guard.replace("continue;","return false;")+'true}\n}\n'
    abi,entries=instrument((work/"abi/catalogue.rs").read_text())
    (work/"observe_bridge.rs").write_text(abi)
    linked='#[path = '+json.dumps(str(work/"observe_bridge.rs"))+'] mod at_bridge;\n'
    linked+='mod store {\n'+store_overlay.body(True)
    linked+='\npub(super) fn matches_entry(name:&str)->bool {entry_key(std::ffi::OsStr::new(name))}\n}\n'
    source=Path("oracle/store_probe.rs").read_text()
    prefix,observe=source.split("fn main()",1)
    source=prefix
    for variant,body in (("stock",stock),("linked",linked.replace("use crate::at_bridge","use super::at_bridge"))):
        source+="mod "+variant+" {\nuse super::*;\n"+body+"\npub(super) fn observe()"+observe+"}\n"
    source+='fn main() { if std::env::args().nth(1).unwrap()=="stock" {stock::observe()} else {linked::observe()} }\n'
    (examples/(name+".rs")).write_text(source)
    cmd=["cargo","rustc","--offline","--locked","-p","exact-apple-tool","--example",name,
         "--message-format=json","--","-L",f"native={work}","-l","static=catalogue"]
    proc=subprocess.run(cmd,cwd=tree,capture_output=True,text=True)
    stream=[json.loads(line) for line in proc.stdout.splitlines()]
    log=work/"store-probe-build.log"
    log.write_text(proc.stderr+"\n".join(line["message"]["rendered"] for line in stream
                                          if line["reason"]=="compiler-message"))
    if proc.returncode:
        raise RuntimeError(log.read_text()[-1500:])
    binary,=[line["executable"] for line in stream if line.get("executable") and line["target"]["name"]==name]

    def run(variant,mode=""):
        with tempfile.TemporaryDirectory(dir=work) as tmp:
            env=dict(os.environ,EXACT_APPLE_CATALOGUE_CACHE=tmp,AT_STORE_CONTROL=mode)
            p=subprocess.run([binary,variant],cwd=tmp,capture_output=True,env=env,timeout=12)
            lines=p.stderr.splitlines(keepends=True)
            if mode:
                assert b"@control "+mode.encode()+b"\n" in lines,mode
            err=b"".join(x for x in lines if not x.startswith(b"@control "))
            files={str(path.relative_to(tmp)):hashlib.sha256(path.read_bytes()).hexdigest()
                   if path.is_file() else None for path in sorted(Path(tmp).rglob("*"))}
            return p.returncode,p.stdout,err,files

    expected=run("stock")
    assert expected[0]==0,expected[:3]
    actual=run("linked")
    assert expected==actual,(expected,actual)
    assert b"hit Ok(true)" in expected[1] and b"inventory false true" in expected[1]
    results={}
    for entry in entries:
        for fault in ("skip","replace"):
            mode=fault+":"+entry
            rc,out,err,files=run("linked",mode)
            if (rc,out,err,files)==expected:
                raise RuntimeError(f"accepted {mode}")
            results[mode]=dict(exit=rc,stdout=out!=expected[1],stderr=err!=expected[2],files=files!=expected[3])
    return dict(command=" ".join(cmd).replace(str(work),"$AT_WORK"),
                observations=len(expected[1].splitlines()),diagnostics=len(expected[2].splitlines()),
                paths=len(expected[3]),stdout_sha256=hashlib.sha256(expected[1]).hexdigest(),
                stderr_sha256=hashlib.sha256(expected[2]).hexdigest(),rejected=results)
