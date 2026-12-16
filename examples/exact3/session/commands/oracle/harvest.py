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
