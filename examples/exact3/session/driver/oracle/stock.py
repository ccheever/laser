import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

HERE=Path(__file__).resolve().parent
sys.path.insert(0,str(HERE.parents[1]/"checks/oracle"))
from counts import totals
from adapter.browser import browser


def prepare(src,tree):
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(src,tree,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
    inputs(src,tree)
    return browser(tree)


def inputs(src,tree):
    text=(src/"session/src/test_driver_tests.rs").read_text()
    app=re.search(r'const APP: &str = r#"(.*?)"#;',text,re.S)[1]
    card=re.search(r'const CARD: &str = r#"(.*?)"#;',text,re.S)[1]
    cases=[]
    extras=[]
    for case in text.split("#[test]")[1:]:
        name=re.search(r'fn (\w+)\(',case)[1]
        case=case.split("const CARD:")[0]
        strings=[m[2] for m in re.finditer(r'(?:b)?r(#+)"(.*?)"\1',case,re.S)]
        tests=[x for x in strings if x.startswith(('test "',"answer fetch ","size "))]
        if not tests and not name.startswith("standalone_tests"): continue
        files=[x for x in strings if x.startswith(('component ','type ','routes '))]
        if name.startswith("standalone_tests"):
            cases.append((name,"BADGE",files[0]))
            continue
        for value in strings:
            if value.startswith('{"app"'): extras.append((name,"app.json",value))
            if value.startswith('export function'): extras.append((name,"app.ts",value))
        body=files[0] if files else app
        if name.startswith("the_failure_test_session"):
            body=app.replace('      text item.title testId="status"','      Badge(id="a")\n      Badge(id="b")\n      text item.title testId="status"')+'\ncomponent Badge\n  props\n    id: string\n  view\n    text id testId=id\n'
        cases.append((name,body,tests[0]))
    cases.extend([("open",app,'test "open"\n  at "/"\n'),("notes","NOTES",(src/"apps/notes/app.test.contract").read_text()),
                  ("card","BADGE",card),("changed","BADGE",card.replace('== "Loading"','== "Renamed"')),
                  ("missing","BADGE",card.replace('expect text "title"','expect text "nonexistent"')),
                  ("bad syntax",app,"test ???")])
    spent=(src/"session/tests/refused-reply.contract").read_text()
    cases.append(("spent",spent,spent))
    examples=tree/"session/examples"
    examples.mkdir(exist_ok=True)
    quote=lambda x:'r####"'+x+'"####'
    (examples/"driver_inputs.inc").write_text("&[\n"+",\n".join("("+",".join(map(quote,row))+")" for row in cases)+"]")
    (examples/"driver_extra.inc").write_text("&[\n"+",\n".join("("+",".join(map(quote,row))+")" for row in extras)+"]")
    shutil.copyfile(HERE/"harvest.rs",examples/"driver_harvest.rs")


def environment(target):
    tmp=target.parent/"dt"
    tmp.mkdir(exist_ok=True)
    os.environ.update(TMPDIR=str(tmp),CARGO_NET_OFFLINE="true",EXACT_SESSION_TEST_PREBUILT="1")
    os.environ.pop("RUST_TEST_THREADS",None)
    os.environ.pop("EXACT_VERIFY_TEST_BINARY",None)


def integration(run,tree):
    results={}
    def cargo(*args):
        return run("cargo",args[0],"--offline","--locked",*args[1:],cwd=tree,check=False)
    build=cargo("build","-p","exact-cli","--bins")
    if build.returncode:
        print(build.stderr[-1600:])
        results["build_failure"]=build.stderr[-3500:]
    for package in ("exact-session","exact-session-verify"):
        p=cargo("test","--no-fail-fast","-p",package,"--","--test-threads=1")
        summary=totals(p.stdout)
        summary["exit"]=p.returncode
        summary["driver_cases"]=re.findall(r"^test test_driver::tests::(.*?) \.\.\. ok$",p.stdout,re.M)
        if p.returncode:
            output="\n".join(re.findall(r"\nfailures:\n.*?test result: FAILED[^\n]*",p.stdout,re.S)) or p.stderr[-4000:]
            summary["output"]=output.replace(str(tree),"$ORACLE").replace(os.environ["TMPDIR"],"$TEMP").replace(str(tree.parent),"$TARGET")
        print(package,summary["passed"],summary["failed"],summary["ignored"],summary["cases_failed"],flush=True)
        results[package]=summary
    return results


if __name__=="__main__":
    target=Path(os.environ["CARGO_TARGET_DIR"])
    tree=target/"driver_ref"
    environment(target)
    print(prepare(Path(os.environ["RUST_TREE"]),tree),flush=True)
    def cmd(*args,cwd=None,check=False):
        return subprocess.run(args,cwd=cwd,check=check,text=True,capture_output=True)
    p=cmd("cargo","run","--offline","--locked","-p","exact-session","--example","driver_harvest",cwd=tree)
    print(p.stderr[-2000:],flush=True)
    (target/"stock.jsonl").write_text(p.stdout)
    (target/"stock.json").write_text(json.dumps(integration(cmd,tree),indent=2))
