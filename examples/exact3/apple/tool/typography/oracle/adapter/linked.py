"""Use the lead's production selection adapter in an isolated Cargo workspace."""
import hashlib, json, os, re, subprocess, sys
from pathlib import Path

group=Path(__file__).resolve().parents[2]
tool=group.parent
work=Path(os.environ["TMPDIR"])/"linked"
os.environ.update(AT_WORK=str(work),CARGO_TARGET_DIR=str(work/"target"),
                  CARGO_PROFILE_DEV_DEBUG="0", CARGO_PROFILE_TEST_DEBUG="0",
                  CARGO_NET_OFFLINE="true",AT_TEST_TMPDIR=str(work.parent.parent.parent))
folder=work/"selection"
folder.mkdir(parents=True,exist_ok=True)
os.chdir(tool)
sys.path.insert(0,str(tool/"selection/oracle"))
sys.path.insert(0,str(tool/"oracle"))
import integration
from adapter import overlay

def suite(package, target, name):
    args=["cargo","test","--offline","--locked","-p",package,*target,"--","--test-threads=1","--nocapture"]
    env=overlay.isolated()
    env["TMPDIR"]=os.environ["AT_TEST_TMPDIR"]
    log=work/(name+".log")
    with log.open("w") as out:
        p=subprocess.run(args,cwd=overlay.tree,stdout=out,stderr=subprocess.STDOUT,env=env)
    text=log.read_text()
    outcomes=re.findall(r"^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;",text,re.M)
    if not outcomes:
        raise RuntimeError(text[-2200:])
    result=dict(command=" ".join(args),exit=p.returncode,suites=len(outcomes),
        calls={f:text.count("K returned "+f+"\n") for f in ["style_rows","typography"]},
        **dict(zip(["passed","failed","ignored"],map(sum,zip(*[map(int,x) for x in outcomes])))))
    if p.returncode:
        result["failure"]=text[-2000:].replace(str(work),"$WORK")
    print(name,result,flush=True)
    return result

def main():
    subprocess.run([sys.executable,"-B","oracle/workspace.py"],check=True)
    os.chdir(tool/"selection")
    # Load this provider's generator, not the lead's replay module.
    sys.path.insert(0,str(tool/"selection/oracle"))
    import replay, link_tests
    link_tests.install_types(folder)
    source=replay.source()
    (folder/"selection.lsrk").write_text(source)
    cmd=[os.environ["LASER"],"build","selection.lsrk","--release","--lean",
         "--static-lib","libselection.a","--emit-abi","abi"]
    with (folder/"build.log").open("w") as out:
        subprocess.run(cmd,cwd=folder,stdout=out,stderr=subprocess.STDOUT,check=True)
    os.chdir(tool)
    os.environ["AT_WORK"]=str(folder)
    integration.install()
    bridge=folder/"abi/apple_tool.rs"
    code=bridge.read_text()
    for name in ["style_rows","typography"]:
        start=code.index("pub fn at_selection_"+name+"(")
        finish=code.index("LaserError::from_status(st)?;",start)+len("LaserError::from_status(st)?;")
        code=code[:finish]+' eprintln!("K returned '+name+'");'+code[finish:]
    bridge.write_text(code)
    for file in ["text_styles.rs",*[f"typography/{name}.rs" for name in
            ["ink","line_height","multiline","paragraph","recycled_label","spacing","support"]]]:
        path=Path("apple/tool/tests")/file
        assert (overlay.tree/path).read_bytes()==(Path(os.environ["RUST_TREE"])/path).read_bytes()
    result=dict(compiler=os.environ["K_PIN"],exact3=os.environ["EXACT3_PIN"],
                provider_sha256=hashlib.sha256(source.encode()).hexdigest(),
                adapter="selection/oracle/integration.py install",build="laser "+" ".join(cmd[1:]))
    result["fixture"]=suite("exact-apple-tool",["--test","text_styles"],"text_styles")
    result["dependent"]=suite("exact-macos",["--no-fail-fast"],"macos")
    (group/"oracle/integration.json").write_text(json.dumps(result,indent=2)+"\n")
    assert result["fixture"]["calls"]["style_rows"] and result["dependent"]["calls"]["typography"]
    assert not result["fixture"]["exit"] and not result["dependent"]["exit"]

if __name__=="__main__": main()
