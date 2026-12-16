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
    code+="use exact_session_host::SourcePosition;\n"+item(lookup,"fn position(")
    lines=lookup[lookup.index("let [line, col, end_line"):lookup.index("let result = json!")]
    code+='fn located_text(file:&str, position:[u32;4], nodes:&Vec<Mounted>)->String {\n'+lines.replace("in &nodes","in nodes")+'text.trim_end().to_string()+"\\n"\n}\n'
    (dest/"private.rs").write_text(code)


def linked(run,tree,dest,report,mode):
    import json, shutil
    extract(tree,dest)
    shutil.copyfile("oracle/adapter/located.rs",dest/"located.rs")
    shutil.copyfile("oracle/adapter/trace.rs",dest/"trace.rs")
    shutil.copyfile("oracle/adapter/parts.rs",dest/"parts.rs")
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
    shutil.copyfile("oracle/property.rs",dest/"property.rs")
    props=run("rustc","--edition=2021","-O","property.rs","-Ldependency=rustlib","-L",".","-lstatic=inspect",
              "--extern","serde_json="+libs["serde_json"],"--extern","exact_style="+libs["exact_style"])
    data=run("./property")
    generated=int(run("./property","1000000"))
    assert generated>=1000000
    report["generated_properties"]=generated
    names=Path("oracle/properties.jsonl")
    if mode=="capture": names.write_text(data)
    assert data==names.read_text()
    report["style_properties"]=len(data.splitlines())
    out=run(*args)
    saved=Path("oracle/vectors.jsonl")
    data=run("./vectors")
    if mode=="capture": saved.write_text(data)
    assert data==saved.read_text()
    report["linked_vectors"]=len(data.splitlines())
    count=int(run("./vectors","fuzz"))
    assert count>=1000000
    report["generated_targets"]=count
    traces=json.loads(run("./vectors","trace"))
    assert traces["cases"]>=1000000 and traces["links"]>=traces["cases"]
    assert all(traces[k]>0 for k in ("omitted","default","invalid_ranges","missing_names","condition_texts"))
    assert sum(traces["base_cases"])==traces["cases"]
    report["generated_traces"]=traces["cases"]
    report["trace_detail"]=traces
    pretty=int(run("./vectors","pretty"))
    assert pretty>=1000000
    report["generated_pretty"]=pretty
    report["generated_per_table_entry"]=tables(run,tree,dest,libs,1000000)
    bypass(run,dest,args,report)


def bypass(run,dest,args,report):
    # Withhold a different generated binding on each run. Reject a missed
    # call through the unchanged equality assertions, even for empty outputs.
    names=["ses_lookup","ses_provenance","ses_select","ses_inspect_describe",
           "ses_inspect_studio","ses_style_read","ses_inspect_located"]
    code=(dest/"inspect.rs").read_text()
    for name in names:
        anchor="pub fn "+name+"("
        assert code.count(anchor)==1
        i=code.index("{",code.index(anchor))+1
        code=code[:i]+f'\nif std::env::args().nth(1).as_deref()==Some("{name}") {{ return Ok(Default::default()); }}\n'+code[i:]
    (dest/"missing.rs").write_text(code)
    source=(dest/"vectors.rs").read_text().replace('include!("inspect.rs")','include!("missing.rs")')
    (dest/"bypass.rs").write_text(source)
    run(*["bypass.rs" if x=="vectors.rs" else x for x in args])
    assert run("./bypass")==Path("oracle/vectors.jsonl").read_text()
    for name in names:
        run("./bypass",name,negative=True)
    report["missing_bindings_refused"]=names


def tables(run,tree,dest,libs,count):
    from shutil import copyfile
    src=(tree/"session/src/lookup.rs").read_text()
    join=src[src.index("    // A same-length source edit"):src.index("    Ok(MountedDeclaration")]
    (dest/"join.rs").write_text("""
fn join(table:&contract::DevelopmentTable,site:&Site,file:&str,verify:bool,plan:&Plan,map:&Map)
    -> Result<(u64,(String,[u32;6]),Option<(String,[u32;6])>),Diagnostic> {
    let changed = || failure(format!(
        "{file}: the source differs from the mounted publication; reopen the app"
    ));
"""+join+"""
    Ok((id,place(file,at.range,at.position),caller.map(|(_, at)| at)))
}
""")
    copyfile("oracle/tables.rs",dest/"tables.rs")
    args=["rustc","--edition=2021","-O","tables.rs","-L",".","-lstatic=inspect","-Ldependency=rustlib"]
    for name in ("contract","exact_plan","sha2"):
        args.extend(["--extern",name+"="+str(libs[name])])
    run(*args)
    seen=int(run("./tables",str(count)))
    assert seen==count
    return seen
