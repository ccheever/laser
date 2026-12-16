"""Hold the production call manifest fixed even when an adapter is changed."""
from pathlib import Path
import re

MANIFEST = Path("oracle/bindings.tsv")


def sites(source):
    fn=None
    for line in source.splitlines():
        signature=re.search(r"\bfn (\w+)(?:<[^>]*>)?\(",line)
        if signature:
            fn=signature[1]
        for name in re.findall(r"k::(ses_\w+)\(",line):
            assert fn
            yield fn,name


def required():
    expected={tuple(line.split("\t")) for line in MANIFEST.read_text().splitlines()}
    found={(file.name,fn,name) for file in Path("oracle/adapter").glob("*.rs")
           if file.name!="probe.rs" for fn,name in sites(file.read_text())}
    assert expected and expected==found,("missing",expected-found,"unexpected",found-expected)
    return {name for _,_,name in expected}


def generated_table(work,run,section):
    path=work/"escapes"
    run("rustc","--edition","2021","-O","oracle/escape_table.rs","-o",path)
    table=run(path).stdout
    assert table==Path("escapes.lsrk").read_text()
    section["escape_transitions"]=table.count("\\x")//4


def focused(work,ws,run,section,focus):
    from adapter import install
    import generated
    assert focus in ("record","layout","replies","between")
    generated.compare(work,ws,run,section,4096,focus)
    install(ws,work/"abi")
    src=ws/"session/src/record.rs"
    original=src.read_text()
    try:
        src.write_text(original+"\n"+Path("oracle/short.rs").read_text()+"\n"+Path("oracle/adapter/probe.rs").read_text())
        tests=["state::record::probe::history_binding_probe"]
        if focus in ("record","replies"):
            tests.append("state::tests::abort_tests::")
        if focus=="between":
            tests.append("state::tests::reader::")
        p=run("cargo","test","--offline","--locked","-p","exact-session","--lib","--",*tests,
              "--test-threads=1",cwd=ws,log="focus.log")
        assert "history_binding_probe ... ok" in p.stdout
        print(p.stdout.split("running ")[-1],flush=True)
    finally:
        src.write_text(original)
