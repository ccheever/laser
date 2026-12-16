import os,shutil
from pathlib import Path

def sdk_cases(work,run,count):
    source=(Path(os.environ["RUST_TREE"])/"apple/tool/src/build/paths.rs").read_text()
    (work/"settings.rs").write_text(source[:source.index("#[doc(hidden)]")])
    recipe=(Path(os.environ["RUST_TREE"])/"apple/tool/src/build/catalogue_recipe.rs").read_text()
    start=recipe.index("pub(super) fn target")
    (work/"target.rs").write_text(recipe[start:recipe.index("\n}",start)+2])
    shutil.copyfile("oracle/sdk_cases.rs",work/"sdk_cases.rs")
    debug=Path(os.environ["CARGO_TARGET_DIR"])/"debug"
    libs=[debug/"deps"]+sorted(debug.glob("build/*/*/out"))
    flags=["-Ldependency="+str(d) for d in libs]
    for name in ["serde","serde_json"]:
        lib=next(p for d in libs for p in d.glob(f"lib{name}-*.rlib"))
        flags+=["--extern",name+"="+str(lib)]
    (work/"link-deps.rsp").write_text("\n".join(flags)+"\n")
    run("rustc","--edition=2021","-Awarnings","-O","sdk_cases.rs","@link-deps.rsp","-L",".","-lstatic=link","-o","sdk_cases")
    actual=int(run("./sdk_cases",count))
    assert actual==count
    return dict.fromkeys(["catalogue_archive","source_paths","link_paths","list_fixtures","fold_sdk_source"],actual)
