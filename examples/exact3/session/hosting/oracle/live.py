"""Capture calls made by the crate's existing test functions in scratch."""
from pathlib import Path
import os
import re
import subprocess


def capture(work,build):
    hosts=work/"session/src/hosts.rs"
    journal=work/"session/src/hosts/journal.rs"
    before=hosts.read_bytes()
    original=journal.read_bytes()
    adapters=Path("oracle/adapter")
    fields=(adapters/"journal.rs").read_text()
    tags=(adapters/"hosts.rs").read_text()
    tap=original.decode()
    for name in ("is_edit","admits","replayed","ensure_replayable"):
        assert tap.count("fn "+name+"(")==1
        tap=tap.replace("fn "+name+"(","fn reference_"+name+"(")
    tap+="\n"+fields[fields.index("fn project("):fields.index("fn index_error")]
    tap+="\n"+fields[fields.index("impl Sent {"):fields.index("    pub(super) fn digest_input")]+"}\n"
    tap+=Path("oracle/live.rs").read_text()
    log=build/"live.tsv"
    log.write_text("")
    try:
        hosts.write_bytes(before+tags[tags.index("fn record_tag"):tags.index("fn capability(")].encode())
        journal.write_text(tap)
        cmd=["cargo","test","--offline","--locked","-p","exact-session","--lib","hosts::tests::","--","--test-threads=1"]
        p=subprocess.run(cmd,cwd=work,text=True,capture_output=True,env={**os.environ,"HOST_TRACE":str(log)})
        (build/"live.log").write_text(p.stdout+p.stderr)
        rows=sorted(set(log.read_text().splitlines()))
        assert rows,(p.stderr+p.stdout)[-3500:]
        data="\n".join(rows)+"\n"
        log.write_text(data)
        cases=re.findall(r"^test (hosts::tests::\S+) \.\.\. (ok|FAILED|ignored)",p.stdout,re.M)
        return dict(command=" ".join(cmd),exit=p.returncode,cases=dict(cases),rows=len(rows),
                    output=p.stdout.partition("\nfailures:\n")[2].replace(str(work),"$TREE").replace(os.environ["TMPDIR"],"$TMP"))
    finally:
        hosts.write_bytes(before)
        journal.write_bytes(original)


calls={
    "admits": ("ses_host_admits", "tag verb answer verdict opened"),
    "edit": ("ses_host_is_edit", "tag verb"),
    "replay": ("ses_host_replayed", "tag expected disposition answer verdict"),
    "barrier": ("ses_host_barrier", "first wanted present"),
}


def render(data):
    text=""
    for i,line in enumerate(sorted(set(row.split("\t")[1] for row in data.splitlines()))):
        op,*args,result=line.split()
        name,fields=calls[op]
        assert len(args)==len(fields.split()) and all(re.fullmatch(r"[0-9]+|true|false",a) for a in [*args,result])
        actual=", ".join(f"{f}: {v}" for f,v in zip(fields.split(),args))
        text+=f"\n@export_abi\npub fn test_ses_host_live_{i}() -> bool:\n\treturn {name}({actual})=={result}\n"
    return text
