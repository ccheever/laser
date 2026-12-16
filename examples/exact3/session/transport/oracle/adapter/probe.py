"""For every binding independently skip K or replace the answer after K runs."""
from pathlib import Path
import re
import shutil


def probe(run,work,target,dest):
    example=work/"session/examples/transport_probe"
    example.mkdir(exist_ok=True)
    src=Path("oracle/adapter")
    shutil.copyfile(src/"probe.rs",example/"main.rs")
    adapters=(src/"probe.rs").read_text().replace("ses_bindings::","k::")
    for name in ("directories.rs","client.rs"):
        code=(src/name).read_text().replace("use ses_bindings as k;","use crate::ses_bindings as k;")
        (example/name).write_text(code)
        adapters+=code
    lines=Path("oracle/lines.rs").read_text().replace("fn main()", "pub fn main()")
    lines=lines.replace("use exact_session::{","use crate::{")
    (example/"lines.rs").write_text(lines)
    functions=[]
    methods=[]
    def inject(match):
        name=match["name"]
        (methods if match["owner"] else functions).append(name)
        # A fresh K directory is all zeros. Poison its count explicitly.
        value="SesClientLog {count: 1, pages: 0}" if name=="ses_transport_log" else "Default::default()"
        return (match["signature"]+
                f'\n if std::env::args().nth(1).as_deref()==Some("skip_{name}") {{ return Ok({value}); }}'+
                '\n let answer = (|| {'+match["body"]+'})();'+
                f'\n if std::env::args().nth(1).as_deref()==Some("replace_{name}") {{ return Ok({value}); }}'+
                '\n answer\n'+match["indent"]+'}')
    pattern=(r"^(?P<signature>(?P<indent> *)pub fn (?P<owner>r#)?(?P<name>\w+)\([^\n]*?\) -> Result<[^\n]*?> \{)"
             r"(?P<body>.*?)^(?P=indent)\}")
    def adapter_call(match):
        if match["owner"] or match["name"].startswith(("ses_","host_")):
            return inject(match)
        return match[0]
    lib=re.sub(pattern,adapter_call,(dest/"transport.rs").read_text(),flags=re.M|re.S)
    assert set(functions)==set(re.findall(r"k::((?:ses|host)_\w+)",adapters)) and functions
    assert methods and all(re.search(r"\."+name+r"\(",adapters) for name in methods)
    entries=[mode+"_"+name for mode in ("skip","replace") for name in functions+methods]
    (example/"ses_bindings.rs").write_text(lib+(src/"send.rs").read_text())
    run("cargo","rustc","--offline","--locked","-p","exact-session","--example","transport_probe","--",
        f"-Lnative={dest}","-lstatic=transport","-lstatic=line","-lstatic=frame",cwd=work)
    exe=target/"debug/examples/transport_probe"
    expected=Path("oracle/lines.jsonl").read_text()
    assert run(exe).stdout==expected
    for name in entries:
        p=run(exe,name,check=False)
        assert p.returncode!=0 or p.stdout!=expected, name
    shutil.rmtree(example)
    print(len(entries),"binding faults rejected",flush=True)
    return entries
