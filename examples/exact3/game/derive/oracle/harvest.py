"""Observe the original classified fixtures and their real rustc results."""
from native import work,sp,json,Path,os
def classified(game):
    src=game/"derive/src"
    (work/"tests").mkdir(exist_ok=True)
    for name in ("untracked.txt","deadline.rs"):
        (work/"tests"/name).write_bytes((src/"tests"/name).read_bytes())
    s=(src/"tests/classified.rs").read_text()
    # Leave the cases and assertions intact. Log the input, definition and
    # actual compiler decision, excluding expanded tokens and temp paths.
    s=s.replace("for token in expand(input).unwrap()",'''println!("INPUT|{}",input);
    for token in expand(input).unwrap()''')
    s=s.replace("let emitted = match expand(bad.clone())",'''println!("INPUT|{}",bad);
            let emitted = match expand(bad.clone())''')
    s=s.replace("expand(input).unwrap().to_string()",'''let answer=expand(input.clone()).unwrap().to_string();
    println!("LOOK|{}|{}",input,answer.matches("Look for a :: Glow").count());
    answer''')
    s=s.replace("if result.status.success() {",'''let def=source.lines().nth(HEADER.lines().count()+1).unwrap();
    let err=String::from_utf8_lossy(&result.stderr);
    let verdict=if result.status.success(){0}else if err.contains("tracks section is given twice"){9}
        else if err.contains("tracked path is given twice"){10}
        else if err.contains("pattern does not mention field"){4}
        else if err.contains("Track"){3}else{panic!("{err}")};
    println!("OUT|{release}|{def}|{verdict}");
    if result.status.success() {''')
    (work/"tests/classified.rs").write_text(s)
    (work/"list.rs").write_bytes((src/"list.rs").read_bytes())
    rust=json.loads((work/"rustc.json").read_text())
    sp.run(rust+["--test",work/"list.rs","-o",work/"fixture"],check=True)
    log=sp.check_output([work/"fixture","--test-threads=1","--nocapture","classified::"],text=True)
    trace=[]
    for line in log.splitlines():
        if "INPUT|" in line: inp=line.split("INPUT|")[1]
        if "LOOK|" in line: trace.append("LOOK|"+line.split("LOOK|")[1])
        if "OUT|" in line: trace.append(inp+"|"+line.split("OUT|")[1])
    assert len(trace)==31,log
    return "\n".join(trace)+"\n"
if __name__=="__main__": print(classified(Path(os.environ["RUST_TREE"])/"game"),end="")

def extras(game):
    rust=json.loads((work/"rustc.json").read_text())
    for name in ("data","list","development"):
        (work/f"{name}.rs").write_bytes((game/f"derive/src/{name}.rs").read_bytes())
    (work/"refusals.rs").write_bytes(Path("oracle/refusals.rs").read_bytes())
    for name in ("refusals","declarations"):
        file=work/"refusals.rs" if name=="refusals" else Path("oracle/declarations.rs")
        sp.run(rust+[file,"-o",work/name],check=True,env={**os.environ,"CARGO_PKG_NAME":"gdr-oracle"})
        txt=sp.check_output([work/name],text=True)
        (work/f"{name}.txt").write_text(txt)
