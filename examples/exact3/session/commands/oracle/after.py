"""Additional Notes suffix experiment. Never alter the Cargo suite or its inputs."""
from pathlib import Path
import json, os, shutil, subprocess, tempfile


def build(src,work,args,run):
    support=src/"session/tests/support"
    for name in ("interfaces.rs","walk-fixtures.rs"):
        shutil.copyfile(support/name,work/name)
    source=(support/"walk.rs").read_text()
    # Append a new function next to private helpers in this harness only.
    # Retain the earlier callback's observations at the three checkpoints.
    i=source.index('    let e = at("reopen", &["reopen", &pressed])?')
    end=source.index("\n}",i)+2
    (work/"notes.rs").write_text(source+"""
pub fn continuation(app: &Path, pressed:String, saved:String, before:String,
                    title_then:Value, asked_then:Vec<(u64,String,String)>) -> Result<(),Wrong> {
    let commands=&Cell::new(0);
    let host=None;
    let kept_web=false;
    let typed_answer="replayed";
    let at=|name,words:&[&str]|run(app,name,words);
    tokens(app,&before,commands)?;
"""+source[i:end]+"\n")
    shutil.copyfile("oracle/after.rs",work/"after.rs")
    run(*args,"after.rs")


def execute(src,work,binary,target):
    # Leave room for Unix socket names under the session root.
    with tempfile.TemporaryDirectory(dir=target.parent,prefix="nt") as folder:
        app=Path(folder)/"a"
        shutil.copytree(src/"apps/notes",app,ignore=shutil.ignore_patterns(".exact"))
        env=dict(os.environ,SES_CLI_BINARY=str(binary),TMPDIR=folder)
        p=subprocess.run([work/"after",app],env=env,capture_output=True,text=True)
        if p.returncode:
            print(p.stderr[-2500:])
            p.check_returncode()
        return json.loads(p.stdout)


def compare(src,work,target,stock,linked):
    assert not stock.samefile(linked)
    a=execute(src,work,stock,target)
    b=execute(src,work,linked,target)
    record={"command":"./after $COPY_OF_NOTES", "stock":a, "linked":b}
    record["matches"]=a==b
    record["checks_passed"]=a["continuation"]==a["close"]=={"Ok":None} and len(a["actions"])==36
    Path("after.json").write_text(json.dumps(record,indent=2)+"\n")
    print("Additional Notes commands",len(a["actions"]),"matches",a==b,flush=True)
    assert record["matches"] and record["checks_passed"]
