"""Call each adapter with one generated binding returning before its K call."""
from pathlib import Path
import re
import shutil


def probe(run,work,target,dest):
    example=work/"session/examples/transport_probe"
    example.mkdir(exist_ok=True)
    src=Path("oracle/adapter")
    shutil.copyfile(src/"probe.rs",example/"main.rs")
    adapters=""
    for name in ("directories.rs","client.rs"):
        code=(src/name).read_text().replace("use ses_bindings as k;","use crate::ses_bindings as k;")
        (example/name).write_text(code)
        adapters+=code
    lines=Path("oracle/lines.rs").read_text().replace("fn main()", "pub fn main()")
    lines=lines.replace("use exact_session::{","use crate::{")
    (example/"lines.rs").write_text(lines)
    entries=[]
    def inject(match):
        name=match[1]
        entries.append(name)
        value="Default::default()"
        return match[0]+f'\n if std::env::args().nth(1).as_deref()==Some("{name}") {{ return Ok({value}); }}'
    lib=re.sub(r"^pub fn (ses_\w+)\(.*?\) -> Result<.*?> \{",inject,
               (dest/"transport.rs").read_text(),flags=re.M)
    assert set(entries)==set(re.findall(r"k::(ses_\w+)",adapters)) and entries
    methods=[]
    def skip_method(match):
        name=match[1]
        methods.append(name)
        return match[0]+f'\n if std::env::args().nth(1).as_deref()==Some("{name}") {{ return Ok(Default::default()); }}'
    lib=re.sub(r"^    pub fn r#(\w+)\(.*?\) -> Result<.*?> \{",skip_method,lib,flags=re.M)
    assert methods and all(re.search(r"\."+name+r"\(",adapters) for name in methods)
    entries.extend(methods)
    (example/"ses_bindings.rs").write_text(lib+(src/"send.rs").read_text())
    run("cargo","rustc","--offline","--locked","-p","exact-session","--example","transport_probe","--",
        f"-Lnative={dest}","-lstatic=transport",cwd=work)
    exe=target/"debug/examples/transport_probe"
    expected=Path("oracle/lines.jsonl").read_text()
    assert run(exe).stdout==expected
    for name in entries:
        p=run(exe,name,check=False)
        assert p.returncode!=0 or p.stdout!=expected, name
    shutil.rmtree(example)
    print(len(entries),"binding faults rejected",flush=True)
    return entries
