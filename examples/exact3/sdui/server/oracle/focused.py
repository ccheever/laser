"""Run the selected committed differential suites against the copy under kmutate."""
from pathlib import Path
import os,re,subprocess,sys,tempfile
suites={
    "sdk":"url urlguard","diagram":"diagram kind scale angle diagramguard","diagnostics":"edit closest fields field schema fix","math":"tex rule rulelimit mathguard",
    "template":"seedguard session stream init preset presetguard","push":"ring resume snapshot override publish tx",
    "demo":"demo artifact demoguard","expr_parser":"formula formula_guard","jsonl":"cell line lineguard syntax workspace","example":"query host policies",
    "manifest":"manifest","lower":"tree","contract_screen":"plan planguard","demo_screen":"showcase frames frameguard",
    "capabilities":"caps typeguard","widget":"doc exprguard","node":"doc exprguard","stream":"doc workspace","patch":"doc patchguard",
    "hints":"doc syntax patchguard fmtguard styleguard exprguard hintguard","builder":"builder builderguard","preview":"doc previewguard","demo_widgets":"payload widgetguard",
    "demo_payload":"payload payloadguard","lib":"batch",
}
def program(module):
    if module in ("transport","messages","scope","hub","request","parser_messages"):
        from http_checks import support
        return support()+"\n"+Path("oracle/http_replay.lsrk").read_text()+"\n"+Path("oracle/http.txt").read_text()
    sources=[Path(m+".lsrk") for m in Path("order").read_text().split()]
    sources += [Path("oracle/replay.lsrk"),Path("oracle/vectors.txt"),Path("oracle/angles.txt"),Path("oracle/guards.txt")]
    raw="\n".join(re.sub(r"^from .* import .*\n|^@export_abi\n","",p.read_text(),flags=re.M) for p in sources)
    return prune(raw,module)

def prune(raw,module):
    raw=re.sub(r"^@export_abi\n","",raw,flags=re.M)
    items=list(re.finditer(r"^(?:pub )?(?:fn|const|record|sum) (\w+)[^\n]*\n(?:\t[^\n]*\n|\n)*",raw,re.M))
    defs={m[1]:m[0] for m in items}
    targets=[m[1] for m in items if m[1].startswith("test_")] if module is None else [name for name in defs if name.startswith("test_ss_") and name[8:].rsplit("_",1)[0] in suites[module].split()]
    assert targets
    needed=set()
    pending=targets[:]
    while pending:
        name=pending.pop()
        if name in needed:continue
        needed.add(name)
        pending.extend(k for k in re.findall(r"\b\w+\b",defs[name]) if k in defs and k not in needed)
    return "\n".join(m[0] for m in items if m[1] in needed)
if __name__=="__main__":
    with tempfile.TemporaryDirectory() as td:
        f=Path(td)/"replay.lsrk"
        f.write_text(program(sys.argv[1]))
        import test_report
        result=subprocess.run([os.environ["LASER"],"test",str(f),*test_report.args],capture_output=True,text=True)
        if result.returncode not in (0,1):
            sys.exit(result.stderr)
        test_report.report(f,result.stdout,result.returncode==1)
        sys.exit(result.returncode)
