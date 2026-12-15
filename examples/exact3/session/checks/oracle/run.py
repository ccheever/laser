"""Generate replay from a stock Cargo example, or use the frozen vectors alone."""
from concurrent.futures import ThreadPoolExecutor
import hashlib
from collections import Counter
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
sys.dont_write_bytecode=True

root = Path.cwd()
laser = os.environ["LASER"]
target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
target.mkdir(parents=True, exist_ok=True)
dest = Path(tempfile.mkdtemp(prefix="session_", dir=target))
tree = target / ("session_measure" if sys.argv[1:]==["bench"] else "session_oracle")
os.environ.update(TMPDIR=str(dest), CARGO_PROFILE_DEV_DEBUG="0", CARGO_PROFILE_TEST_DEBUG="0",
                  CARGO_NET_OFFLINE="true", RUST_TEST_THREADS="2")
mode = sys.argv[1] if len(sys.argv)>1 else "all"
frozen = Path("oracle/vectors.jsonl")
report = dict(host=platform.platform(), rust_pin=os.environ["EXACT3_PIN"],
              compiler_pin=os.environ["K_PIN"], rustc=subprocess.check_output(
                  ["rustc","--version"],text=True).strip())
phase = "rung1"


def run(*args, cwd=root, expect=True, section_key=None):
    section=report.setdefault(section_key or phase, {})
    line=shlex.join([str(x) for x in args]).replace(laser,"$LASER")
    line=line.replace(str(dest),"$BUILD").replace(str(target),"$CARGO_TARGET_DIR")
    section.setdefault("commands",[]).append(line)
    p=subprocess.run(args,cwd=cwd,text=True,capture_output=True)
    if expect and p.returncode:
        print((p.stdout+p.stderr)[-3500:],file=sys.stderr)
        raise RuntimeError(line)
    return p


def cargo(action,*args):
    return run("cargo",action,"--offline","--locked",*args,cwd=tree)


def literal(s):
    return 'b"'+''.join(f'\\x{x:02x}' for x in s.encode())+'"'


def replay():
    lines=Path("oracle/replay.lsrk").read_text()
    rows=frozen.read_text().splitlines()
    for i,row in enumerate(rows):
        if json.loads(row)[0] in ("parse","match"):
            from render import request
            lines+=request(json.loads(row),i,literal)
            continue
        if json.loads(row)[0] in ("law","trace"):
            from render import table
            lines+=table(json.loads(row),i,literal)
            continue
        kind,name,variant,message,op,word,times=json.loads(row)
        lines+=f'\npub fn test_ses_reply_{i}() -> bool:\n'
        lines+=f'\treturn ses_reply_case(kind: {kind}, name: {literal(name)}, variant: {variant}, expected: {literal(message)}, op: {op}, word: {word}, times: {times})\n'
    return lines+Path("oracle/table_tests.lsrk").read_text()+Path("oracle/body_tests.lsrk").read_text()


def check(source, tests):
    suite=dest/"replay.lsrk"
    suite.write_text(source+'\n'+tests)
    stats=json.loads(run(laser,"test",suite,"--json").stdout)
    count=tests.count("pub fn test_")
    assert stats["ok"] and stats["passed"]==count
    assert set(stats["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    print(count, "passed in each of", stats["arms"],flush=True)
    return suite,stats


def mutations(source,tests):
    rejected=[]
    for i,mutation in enumerate(Path("oracle/seeds.tsv").read_text().splitlines()):
        old,new=mutation.split("\t")
        assert old in source,old
        path=dest/f"mutant_{i}.lsrk"
        path.write_text(source.replace(old,new,1)+"\n"+tests)
        p=run(laser,"test",path,"--json",expect=False,section_key="rung2")
        assert p.returncode!=0 and json.loads(p.stdout)["failed"]>0, (mutation,p.stdout[:300])
        rejected.append(mutation)
        print("refused",i+1,old,flush=True)
    report["rung2"]["rejected"]=rejected


def main():
    global phase
    for f in sorted(Path("vendor/base").glob("*.lsrk")):
        if mode!="replay":
            snap=sorted(Path("../../base/snapshot").glob("[0-9][0-9][0-9]"))[-1]
            assert f.read_bytes()==(snap/f.name).read_bytes(), f
            report.setdefault("base",{})[f.name]=snap.name
            print(f.name,"matches base",snap.name,flush=True)
        shutil.copyfile(f,dest/f.name)
    files=["shared","lex/lib","lex/text","lex/debug_ranges","lex/type_display","lex/grammar_table","members/tool","members/test_steps"]
    imports='from "number.lsrk" import base_digits\nfrom "text.lsrk" import base_compare, base_scalar, base_validate, base_encode_scalar\nfrom "radix.lsrk" import base_nibble\n'
    contract=imports
    for name in files:
        f=Path("vendor/contract/syntax")/(name+".lsrk")
        if mode!="replay":
            assert f.read_bytes()==(Path("../..")/f.relative_to("vendor")).read_bytes(),f
        contract+=f.read_text()+"\n"
    (dest/"cs.lsrk").write_text(contract+Path("debug.lsrk").read_text())
    source='from "number.lsrk" import base_digits, base_integer\nfrom "text.lsrk" import base_compare, base_validate\nfrom "cs.lsrk" import cs_failure_line, ses_debug_word, ses_debug_byte\nfrom "json.lsrk" import base_unquote\nfrom "pull.lsrk" import base_pull\n'
    source+="\n".join(Path(f).read_text() for f in ("failure.lsrk","faults.lsrk","body.lsrk","wire.lsrk"))
    impl=dest/"session.lsrk"
    impl.write_text(source)
    if mode=="replay":
        check(source,replay())
        return
    for arch in ("native64","wasm32"):
        v=json.loads(run(laser,"verify",impl,"--lean","--target="+arch,"--json").stdout)
        assert v["ok"] and v["lean_certify_ok"]
        a=v["lean_approved_sites"]
        report[phase][arch]=dict(approved=a,residual=v["lean_total_sites"]-a)
    run(laser,"build",impl,"--lean","--release","--emit-abi",dest,"--static-lib",dest/"libsession.a")
    run(laser,"build",impl,"--lean","--release","--target=wasm32","-o",dest/"session.wasm")
    phase="rung2"
    if mode not in ("k-only","replay"):
        ref=Path(os.environ["RUST_TREE"]).resolve()
        if tree.exists():
            shutil.rmtree(tree)
        shutil.copytree(ref,tree,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
        examples=tree/"session/examples"
        examples.mkdir(exist_ok=True)
        if mode=="bench":
            from timing import baseline
            phase="bench"
            result=baseline(run,cargo,tree,target,dest)
            report[phase].update(result)
            Path("bench.json").write_text(json.dumps(report,indent=2)+"\n")
            return
        shutil.copyfile("oracle/reference.rs",examples/"ses_reference.rs")
        for name in ("traces.rs","pack.rs","requests.rs"):
            shutil.copyfile(Path("oracle")/name,examples/name)
        actual=cargo("run","--quiet","-p","exact-session","--example","ses_reference").stdout
        assert actual==frozen.read_text(),"reference vectors changed"
        print(len(actual.splitlines()),"vectors matched Rust",flush=True)
        os.environ["SES_BINDINGS"]=str(dest/"session.rs")
        shutil.copyfile("oracle/compare.rs",examples/"ses_compare.rs")
        cargo("rustc","-p","exact-session","--example","ses_compare","--",
              "-Copt-level=3",f"-Lnative={dest}","-lstatic=session")
        output=run(target/"debug/examples/ses_compare").stdout
        scalars,n,*totals=map(int,output.split())
        assert len(totals)==6 and n>=1_000_000 and min(totals)>0 and scalars>0
        assert sum(totals[:3])==sum(totals[3:])==n
        report[phase].update(unicode_scalars=scalars,generated_per_entry=n,
            parse_valid_invalid_unsupported=totals[:3],mismatch_match_error=totals[3:])
        print("Unicode, generated and results",output,flush=True)
        from skip import probe
        report[phase]["adapter_skips_rejected"]=probe(cargo,run,tree,target,dest)
        for name in ("ses_reference.rs","traces.rs","requests.rs","pack.rs","ses_compare.rs"):
            (examples/name).unlink()
    tests=replay()
    suite,stats=check(source,tests)
    run(laser,"build",suite,"--lean","--release","--target=wasm32","-o",dest/"suite.wasm")
    n=int(run("node","oracle/wasm.js",dest/"suite.wasm").stdout)
    assert n==stats["passed"]
    report[phase].update(wasm=n, passed=n, arms=stats["arms"],
        vectors=len(frozen.read_text().splitlines()), sha256=hashlib.sha256(frozen.read_bytes()).hexdigest())
    if mode=="k-only":
        print(json.dumps(report,indent=2))
        return
    from adapter import integrated
    # The reference adds a digest, pid and timestamp to the socket basename.
    with tempfile.TemporaryDirectory(prefix="",dir=target.parent) as short, ThreadPoolExecutor(1) as pool:
        os.environ["TMPDIR"]=short
        checking=pool.submit(mutations,source,tests)
        phase="stock"
        stock_ok=integrated(run,tree,dest,report.setdefault(phase,{}),stock=True)
        phase="rung3"
        ok=integrated(run,tree,dest,report.setdefault(phase,{}))
        from counts import normalize
        normalize(report)
        for package in ("exact-session","exact-session-verify"):
            if package in report[phase] and package in report["stock"]:
                a=Counter(report["stock"][package]["cases_failed"])
                b=Counter(report[phase][package]["cases_failed"])
                report[phase][package]["only_with_k"]=sorted((b-a).elements())
                report[phase][package]["only_in_stock"]=sorted((a-b).elements())
        report[phase]["ok"]=ok
        report["stock"]["ok"]=stock_ok
        checking.result()
    Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
    if not ok or not stock_ok:
        raise SystemExit(1)


try:
    main()
finally:
    shutil.rmtree(dest)
