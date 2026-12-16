"""Build the private Rust oracles and run the seeded grammar differential."""
import json
import os
from pathlib import Path
import shutil
import subprocess

def reference():
    work = Path.cwd()
    here = Path(__file__).resolve().parent
    game = Path(os.environ["RUST_TREE"])/"game"
    env = dict(os.environ, SCHEMA_ABI=str(work/"abi/schema.rs"), CARGO_PKG_NAME="exact-game-core")
    artifacts = [json.loads(line) for line in Path("cargo.log").read_text().splitlines() if line.startswith("{")]
    libs = [Path(f) for a in artifacts for f in a.get("filenames",[])]
    args = ["rustc","--edition=2021","-O","-C","debug-assertions=yes","-C","overflow-checks=yes",
            *sorted({"-Ldependency="+str(p.parent) for p in libs})]
    core = work/"fuzz-game/core"
    lib = work/"libschema_reference.rlib"
    if not core.exists():
        shutil.copytree(game/"core/src",core/"src")
        shutil.copyfile(game/"README.md",core.parent/"README.md")
    # Call the actual private Schema routines. Keep the original module
    # bodies byte-identical and append two public bridges to a scratch lib.
    extra = '''
fn schema_fetch(_: u64, _: u32, _: u32, _: &[u64], bytes: &[u8], dst: &mut [u8]) -> u32 {
    dst.copy_from_slice(bytes);
    1
}
fn schema_bytes<R: Resource + AsRef<[u8]>>(kind: u64, value: &R, dst: &mut [u8]) -> bool {
    assert_eq!(kind, R::ID);
    let erased: &dyn AnyResource = value;
    let typed = erased.as_any().downcast_ref::<R>().unwrap();
    dst.copy_from_slice(typed.as_ref());
    true
}
pub fn audit_registration(r: Registration) -> Result<(usize,usize), SimError> {
    let schema = registry::Schema::new(r)?;
    Ok((schema.columns.len(),schema.resources.len()))
}
pub fn audit_layout() -> impl Fn(Shape) -> Result<(), SimError> {
    let schema = registry::Schema::new(Registration::new()).unwrap();
    move |shape| schema.check_layouts(shape)
}
'''
    (core/"src/lib.rs").write_text((game/"core/src/lib.rs").read_text()+extra+(here/"adapter/observe.rs").read_text())
    deps=[]
    for dep in ["data","derive","durable","math","store"]:
        name="exact_game_"+dep
        file=next(p for p in libs if p.name.startswith("lib"+name+"-") and p.suffix in (".rlib",".so",".dylib"))
        deps+=["--extern",f"{name}={file}"]
    with Path("fuzz-build.log").open("w") as log:
        subprocess.run(args+deps+["--crate-type=rlib","--crate-name=exact_game_core",
                       core/"src/lib.rs","-o",lib],cwd=game,env=env,check=True,stderr=log)
    subprocess.run(args+["--extern",f"exact_game_core={lib}","--crate-name=schema_effects",
                       here/"effects.rs","-o",work/"stock_effects"],cwd=game,env=env,check=True)
    with Path("effects-stock.log").open("w") as out, Path("effects-stock.err").open("w") as err:
        subprocess.run(["./stock_effects"],stdout=out,stderr=err,check=True)
    return work,here,game,env,args,lib


def check_fuzz():
    work,here,game,env,args,lib = reference()
    # Exercise the original panic format arms without invoking the hook
    # or unwinding a million times.
    text = (game/"core/src/engine.rs").read_text()
    arms = text.split('match w.schema.owner(C::LIST) {',1)[1].split('\n    }',1)[0]
    (work/"denial.rs").write_text("match owner {"+arms.replace("panic!(", "format!(")+"\n}")
    subprocess.run(args+["--extern",f"exact_game_core={lib}","-Lnative="+str(work),
                   "-lstatic=schema",here/"fuzz.rs","-o",work/"fuzz"],cwd=game,
                   env=dict(env,DENIAL_SOURCE=str(work/"denial.rs")),check=True)
    output = subprocess.check_output(["./fuzz"],text=True)
    Path("fuzz.log").write_text(output)
    print(output,flush=True)
    results = {}
    for line in output.splitlines():
        name,ok,bad = line.split()
        minimum = 140_000 if name.startswith("edge_") else 1_000_000
        assert int(ok)+int(bad)>=minimum and int(ok)>0
        assert int(bad)==0 if name=="digest" else int(bad)>0
        results[name] = dict(accepted=int(ok),refused=int(bad))
    edges = {"edge_"+tag for tag in "bool u8 i16 u32 u64 f32 f64 option list enum".split()}
    assert set(results)==edges | {"windows","declared","staged","saved","supplied","digest","data","store","layouts","admission","messages","denials","payload","slots","games","rebuild","args_unit","args_bool","args_u32","args_u64","args_f32","args_f64"}
    return results

if __name__=="__main__":
    check_fuzz()
