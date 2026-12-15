from pathlib import Path
import shutil, os, subprocess

def prepare(work,tree,run):
    abi=work/"abi"
    src=Path("oracle/adapter")
    shutil.copy(src/"constants.rs",work)
    run(3,"rustc","--edition=2021","constants.rs","-L","abi","-lstatic=catalogue","-o","constants")
    constants=run(3,"./constants","0","false","false","false")
    dest=work/"overlay"
    if not dest.exists():
        shutil.copytree(tree,dest,symlinks=True,ignore=shutil.ignore_patterns(".git","target","node_modules"))
    module=Path("engine/core-plan")
    target=dest/module
    shutil.copy(src/"build.rs",target)
    for name in ["vocab","support","catalog","terminal","rows"]:
        path=Path("src",name+".rs")
        body=(src/path.name).read_text()
        original=(tree/module/path).read_text()
        if name=="support":
            body=original.split("impl Lower {")[0]+body
        if name=="vocab":
            body=original.split("pub fn list_row_inset")[0]+body
        if name=="catalog":
            import re
            names=re.findall(r'"(?:table|pool)\.(\w+)"',constants.split('pub const SECTIONS:')[1].split(';')[0])
            assert len(names)==63
            body=body.replace("SECTION_LENGTHS",",".join(f"p.{name}.len()" for name in names))
        (target/path).write_text(body)
    lib=module/"src/lib.rs"
    (dest/lib).write_text((tree/lib).read_text()+'\n#[allow(dead_code,unused_imports)] mod k {include!(concat!(env!("CP_CATALOGUE_ABI"),"/catalogue.rs"));}\n')
    return dest
