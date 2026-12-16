"""Expose private Rust functions without editing reference files."""
from pathlib import Path


def item(text, signature):
    first=text.index(signature)
    return text[first:text.index("\n}",first)+2]+"\n"


def extract(tree,dest):
    src=tree/"session/src"
    selection=(src/"cli/selection.rs").read_text()
    cli=(src/"cli.rs").read_text()
    style=(src/"style.rs").read_text()
    studio=(src/"studio_cli.rs").read_text()
    code="".join(item(cli,"fn "+n+"(") for n in ("record","explained"))
    code+="".join(item(selection,"fn "+n+"(") for n in ("unavailable","describe","target_query"))
    code+="".join(item(style,"fn "+n+"(") for n in ("range","origin","text"))
    code+=item((src/"lookup.rs").read_text(),"fn ios(")
    # The operation builder has two free variables and one file read.
    expr=studio[studio.index("let op = match"):studio.index("let said = ask")]
    code+="""
fn board(r:&Request)->Result<(BoardOp, Option<Bounds>),Diagnostic>{
    """+expr+"Ok((op,bounds))\n}\n"
    code+=item(cli,"fn target(")+item(cli,"fn internal(")
    lookup=(src/"lookup.rs").read_text()
    lines=lookup[lookup.index("let [line, col, end_line"):lookup.index("let result = json!")]
    code+='fn located_text(file:&str, position:[u32;4], nodes:&Vec<Mounted>)->String {\n'+lines.replace("in &nodes","in nodes")+'text.trim_end().to_string()+"\\n"\n}\n'
    (dest/"private.rs").write_text(code)


def linked(run,tree,dest,report,mode):
    import json, shutil
    extract(tree,dest)
    shutil.copyfile("oracle/adapter/located.rs",dest/"located.rs")
    shutil.copyfile("oracle/adapter/trace.rs",dest/"trace.rs")
    shutil.copyfile("oracle/vectors.rs",dest/"vectors.rs")
    messages=run("cargo","build","--locked","--offline","-p","exact-cli","--bins","--message-format=json",cwd=tree)
    libs={}
    args=["rustc","--edition=2021","-O","vectors.rs","-L",".","-lstatic=inspect"]
    deps=dest/"rustlib"
    if deps.exists(): shutil.rmtree(deps)
    deps.mkdir()
    for line in messages.splitlines():
        row=json.loads(line)
        if row["reason"]!="compiler-artifact": continue
        for name in row["filenames"]:
            if name.endswith((".rlib",".dylib",".so")):
                libs[row["target"]["name"]]=name
                (deps/Path(name).name).symlink_to(name)
    for lib in ("serde_json","exact_session","exact_op","exact_studio","exact_diag","exact_style_api","exact_engine_api","exact_session_host"):
        args+=["--extern",lib+"="+libs[lib]]
    args.append("-Ldependency=rustlib")
    out=run(*args)
    saved=Path("oracle/vectors.jsonl")
    data=run("./vectors")
    if mode=="capture": saved.write_text(data)
    assert data==saved.read_text()
    report["linked_vectors"]=len(data.splitlines())
    count=int(run("./vectors","fuzz"))
    assert count>=1000000
    report["generated_targets"]=count
