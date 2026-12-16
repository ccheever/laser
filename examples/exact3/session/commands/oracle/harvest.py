"""Extract the private functions verbatim from cli.rs in a scratch example."""
from pathlib import Path
import os
import re
import shutil
import subprocess


def harvest(run):
    target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
    tree=target/"session_commands_reference"
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(os.environ["RUST_TREE"],tree,symlinks=True,
                    ignore=shutil.ignore_patterns(".git","target"))
    src=tree/"session/src"
    cli=(src/"cli.rs").read_text()
    cases=(src/"origin_tests/closed.rs").read_text()
    rows=re.findall(r"\bsaid\(([\d_ ,]+)\)",cases)
    assert len(rows)==cases.count("said(")>0
    examples=tree/"session/examples"
    private=examples/"private"
    private.mkdir(parents=True)
    (private/"closed.rs").write_text("["+",".join("("+r+")" for r in rows)+"]")
    (private/"close.rs").write_text(cli[cli.index("pub(crate) fn not_saved("):cli.index("/// The session's name:")])
    shutil.copyfile("oracle/stock.rs",examples/"ses_commands.rs")
    run("cargo","build","--offline","--locked","--release","-p","exact-session",
        "--example","ses_commands",cwd=tree)
    return run(target/"release/examples/ses_commands")


if __name__=="__main__":
    def output(*cmd,**kwargs):
        return subprocess.check_output(cmd,text=True,**kwargs)
    print(harvest(output),end="")


def harvest_clock(run):
    target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
    tree=target/"session_commands_reference"
    examples=tree/"session/examples"
    private=examples/"private"
    cli=(tree/"session/src/cli.rs").read_text()
    helper=cli[cli.index("fn target("):cli.index("pub fn open(")]
    pos=cli.index("    let by_ms = match target(request)")
    parse=cli[pos:cli.index("    run(request,",pos)]
    (private/"clock.rs").write_text(helper+"fn parse(request:&Request)->Result<Option<f64>,String>{\n"+parse+"    Ok(by_ms)\n}\n")
    words=[]
    for name in ("scroll_clock","wait_conditions"):
        cases=(tree/f"session/tests/{name}.rs").read_text()
        calls=re.findall(r'\["clock", ("[^"]*")\]',cases)
        assert len(calls)==cases.count('["clock",')>0
        words.extend(calls)
    (private/"targets.rs").write_text("["+",".join(words)+"]")
    shutil.copyfile("oracle/turns.rs",private/"turns.rs")
    shutil.copyfile("oracle/clock.rs",examples/"ses_clock.rs")
    run("cargo","build","--offline","--locked","--release","-p","exact-session",
        "--example","ses_clock",cwd=tree)
    return run(target/"release/examples/ses_clock",cwd=private)


def harvest_settlement(run):
    target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
    tree=target/"session_commands_reference"
    examples=tree/"session/examples"
    private=examples/"private"
    cli=(tree/"session/src/cli.rs").read_text()
    functions=[]
    for f in ("released","settled_at","report_reply_refusal"):
        start=cli.index("fn "+f+"(")
        functions.append(cli[start:cli.index("\n}",start)+2])
    (private/"settlement.rs").write_text("\n".join(functions)+"\n")
    shutil.copyfile("oracle/settlement.rs",examples/"ses_settlement.rs")
    run("cargo","build","--offline","--locked","--release","-p","exact-session",
        "--example","ses_settlement",cwd=tree)
    return run(target/"release/examples/ses_settlement",cwd=private)


def harvest_refusal(run):
    target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
    tree=target/"session_commands_reference"
    examples=tree/"session/examples"
    private=examples/"private"
    cli=(tree/"session/src/cli.rs").read_text()
    functions=[next(l for l in cli.splitlines() if l.startswith("type Pick<"))]
    for f in ("record","explained","not_running","internal","refused","engine_refused",
              "reply_owner_refused","asked","find","conflicting","app"):
        start=cli.index("fn "+f+("<" if f=="asked" else "("))
        functions.append(cli[start:cli.index("\n}",start)+2])
    (private/"refusal.rs").write_text("\n".join(functions)+"\n")
    shutil.copyfile("oracle/refusal.rs",examples/"ses_refusal.rs")
    run("cargo","build","--offline","--locked","--release","-p","exact-session",
        "--example","ses_refusal",cwd=tree)
    return run(target/"release/examples/ses_refusal",cwd=private)


def harvest_engine(run):
    target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
    tree=target/"session_commands_reference"
    examples=tree/"session/examples"
    private=examples/"private"
    cli=(tree/"session/src/cli.rs").read_text()
    lib=(tree/"session/src/lib.rs").read_text()
    macro=lib.index("macro_rules! pick")
    functions=[lib[macro:lib.index("\n}",macro)+2],
               next(l for l in cli.splitlines() if l.startswith("type Pick<"))]
    for f in ("record","explained","not_running","internal","refused","engine_refused",
              "ask","asked","outstanding","settle","settled"):
        start=cli.index("fn "+f+("<" if f in ("ask","asked") else "("))
        functions.append(cli[start:cli.index("\n}",start)+2])
    (private/"engine.rs").write_text("\n".join(functions)+"\n")
    shutil.copyfile("oracle/engine.rs",examples/"ses_command_engine.rs")
    run("cargo","build","--offline","--locked","--release","-p","exact-session",
        "--example","ses_command_engine",cwd=tree)
    return run(target/"release/examples/ses_command_engine",cwd=private)


def harvest_step(run):
    target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
    tree=target/"session_commands_reference"
    examples=tree/"session/examples"
    private=examples/"private"
    cli=(tree/"session/src/cli.rs").read_text()
    functions=[next(l for l in cli.splitlines() if l.startswith("type Pick<"))]
    for f in ("record","explained","not_running","internal","refused","engine_refused",
              "reply_owner_refused","asked","on","host_op","other","host_requests","step","settled"):
        start=cli.index("fn "+f+("<" if f=="asked" else "("))
        functions.append(cli[start:cli.index("\n}",start)+2])
    start=cli.index("struct HostEdit {")
    functions.append(cli[start:cli.index("\n}",cli.index("fn hosted(",start))+2])
    (private/"step.rs").write_text("\n".join(functions)+"\n")
    shutil.copyfile("oracle/step.rs",examples/"ses_command_step.rs")
    run("cargo","build","--offline","--locked","--release","-p","exact-session",
        "--example","ses_command_step",cwd=tree)
    return run(target/"release/examples/ses_command_step",cwd=private)


def harvest_input(run):
    target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
    tree=target/"session_commands_reference"
    examples=tree/"session/examples"
    private=examples/"private"
    cli=(tree/"session/src/cli.rs").read_text()
    functions=[]
    for f in ("turns","verdict","input"):
        start=cli.index("fn "+f+"(")
        functions.append(cli[start:cli.index("\n}",start)+2])
    (private/"input.rs").write_text("\n".join(functions)+"\n")
    start=cli.index("    let motion = match ",cli.index("pub fn scroll("))
    end=cli.index("    run(request,",start)
    parse="fn parse(request:&Request)->Result<ScrollMotion,String>{\n"+cli[start:end]+"    Ok(motion)\n}\n"
    start=cli.index('format!(\n                "offset ',end)
    end=cli.index(");",start)
    display="fn display(position:ScrollPosition)->String{\n"+cli[start:end]+"\n}\n"
    (private/"motion.rs").write_text(parse+display)
    original=(tree/"session/tests/scroll_clock.rs").read_text()
    rows=re.findall(r'"scroll", "products", "--(by|to)", "([^"]+)"',original)
    assert len(rows)==original.count('"scroll"')>0
    (private/"motions.rs").write_text(repr(rows).replace("'",'"'))
    shutil.copyfile("oracle/input.rs",examples/"ses_command_input.rs")
    run("cargo","build","--offline","--locked","--release","-p","exact-session",
        "--example","ses_command_input",cwd=tree)
    return run(target/"release/examples/ses_command_input",cwd=private)


def harvest_handles(run):
    target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
    tree=target/"session_commands_reference"
    examples=tree/"session/examples"
    private=examples/"private"
    cli=(tree/"session/src/cli.rs").read_text()
    lib=(tree/"session/src/lib.rs").read_text()
    macro=lib.index("macro_rules! pick")
    functions=[lib[macro:lib.index("\n}",macro)+2],
               next(l for l in cli.splitlines() if l.startswith("type Pick<"))]
    for f in ("record","explained","not_running","internal","refused","ask","asked",
              "acted","handle_outcome","wait_handle","handles"):
        start=cli.index(("pub " if f=="handles" else "")+"fn "+f+("<" if f in ("ask","asked") else "("))
        functions.append(cli[start:cli.index("\n}",start)+2])
    (private/"handles.rs").write_text("\n".join(functions)+"\n")
    shutil.copyfile("oracle/handles.rs",examples/"ses_command_handles.rs")
    run("cargo","build","--offline","--locked","--release","-p","exact-session",
        "--example","ses_command_handles",cwd=tree)
    return run(target/"release/examples/ses_command_handles",cwd=private)


def harvest_open(run):
    target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
    tree=target/"session_commands_reference"
    examples=tree/"session/examples"
    private=examples/"private"
    cli=(tree/"session/src/cli.rs").read_text()
    functions=[]
    for f in ("record","explained","not_running","internal","refused","unrouted","open_host"):
        start=cli.index(("pub(crate) " if f=="open_host" else "")+"fn "+f+"(")
        functions.append(cli[start:cli.index("\n}",start)+2])
    (private/"open.rs").write_text("\n".join(functions)+"\n")
    shutil.copyfile("oracle/open.rs",examples/"ses_command_open.rs")
    run("cargo","build","--offline","--locked","--release","-p","exact-session",
        "--example","ses_command_open",cwd=tree)
    return run(target/"release/examples/ses_command_open",cwd=private)


def harvest_wait(run):
    target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
    tree=target/"session_commands_reference"
    examples=tree/"session/examples"
    private=examples/"private"
    cli=(tree/"session/src/cli.rs").read_text()
    lib=(tree/"session/src/lib.rs").read_text()
    macro=lib.index("macro_rules! pick")
    functions=[lib[macro:lib.index("\n}",macro)+2],
               next(l for l in cli.splitlines() if l.startswith("type Pick<"))]
    for f in ("record","explained","not_running","internal","refused","ask","asked",
              "acted","conflicting","wait_handle","wait"):
        start=cli.index(("pub " if f=="wait" else "")+"fn "+f+("<" if f in ("ask","asked") else "("))
        functions.append(cli[start:cli.index("\n}",start)+2])
    (private/"wait.rs").write_text("\n".join(functions)+"\n")
    shutil.copyfile("oracle/wait.rs",examples/"ses_command_wait.rs")
    run("cargo","build","--offline","--locked","--release","-p","exact-session",
        "--example","ses_command_wait",cwd=tree)
    return run(target/"release/examples/ses_command_wait",cwd=private)


def harvest_start(run):
    target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
    tree=target/"session_commands_reference"
    examples=tree/"session/examples"
    private=examples/"private"
    cli=(tree/"session/src/cli.rs").read_text()
    functions=[next(l for l in cli.splitlines() if l.startswith("const VERIFY_WAIT_MS:"))]
    for f in ("target","app","acted","turns","handle_outcome","wait_handle","conflicting","unrouted","open","verify"):
        start=cli.index(("pub " if f in ("open","verify") else "")+"fn "+f+"(")
        functions.append(cli[start:cli.index("\n}",start)+2])
    (private/"start.rs").write_text("\n".join(functions)+"\n")
    shutil.copyfile("oracle/start.rs",examples/"ses_command_start.rs")
    run("cargo","build","--offline","--locked","--release","-p","exact-session",
        "--example","ses_command_start",cwd=tree)
    return run(target/"release/examples/ses_command_start",cwd=private)
