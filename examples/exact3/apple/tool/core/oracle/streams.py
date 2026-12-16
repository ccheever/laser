from pathlib import Path
import json, shutil, os

def compare(run,work,src):
    original=src.read_text()
    a=original.index("pub(super) fn artifact_archive(")
    b=original.index("\n}",a)+2
    (work/"artifact_reference.rs").write_text(original[a:b].replace("pub(super) fn","fn"))
    shutil.copyfile("oracle/streams.rs",work/"streams.rs")
    messages=run("cargo","build","--offline","--locked","--release","-p","serde_json","--message-format=json",
                 cwd=Path(os.environ["RUST_TREE"]),log="serde.log")
    rows=[json.loads(x) for x in messages.splitlines()]
    libs=[Path(f) for x in rows if x.get("reason")=="compiler-artifact" for f in x["filenames"] if f.endswith(".rlib")]
    lib,=[p for p in libs if p.name.startswith("libserde_json")]
    args=[f"-Ldependency={p}" for p in sorted(set(x.parent for x in libs))]
    run("rustc","-Awarnings","--edition=2021","-O","-Cpanic=abort","-Clto","streams.rs","--extern",f"serde_json={lib}",*args,
        "-L",".","-lstatic=coreport","-o","streams",log="streams.build")
    n,matched,edits=map(int,run("./streams",log="streams.log").split())
    assert n>=1000000 and 0<matched<n and edits>0
    return dict(streams=n,matched=matched,insertions=edits)
