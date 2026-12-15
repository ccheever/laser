import os, shutil, sys, re
from pathlib import Path
import subprocess

def tree(work,name='checkout'):
    rust=Path(os.environ['RUST_TREE'])
    dest=work/name
    if dest.exists(): shutil.rmtree(dest)
    shutil.copytree(rust,dest,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
    return dest

def harvest(work,run):
    root=tree(work,'stock')
    src=root/'web/src'
    lib=src/'lib.rs'
    lib.write_text(lib.read_text()+'\n#[cfg(test)] mod images_original;\n')
    world=src/'world.rs'
    world.write_text(world.read_text()+"""
#[cfg(test)]
pub(crate) fn set_image_test_flags(w:&mut Worlds,flags:u32){
    w.names.clear();
    w.scales.clear();
    if flags&1!=0 {w.scales.insert("x".into(),exact_plan::Code{offset:0,len:0});}
    if flags&2!=0 {w.names.insert("x".into());}
}
""")
    g=(src/'img_dims.rs').read_text().split('let src = concat!(',1)[1].split(');',1)[0]
    v=(src/'media.rs').read_text().split('r#"component App',1)[1].split('"#',1)[0]
    (src/'images_original.rs').write_text('const GEOMETRY:&str=concat!('+g+');\nconst VIDEO:&str=r#"component App'+v+'"#;\n'+Path('oracle/harvest.rs').read_text()+Path('oracle/axis.rs').read_text())
    assets=src/'assets.rs'
    raw=(root/'web/tests/root-assets.rs').read_text()
    inputs=[s for s in re.findall('r#"(.*?)"#',raw,re.S) if 'component App' in s and 'image ' in s]
    inputs+=re.findall('r#"(.*?)"#',assets.read_text(),re.S)
    assert len(inputs)==6,len(inputs)
    from programs import programs
    inputs.extend(programs())
    values=','.join('r#"'+s+'"#' for s in inputs)
    assets.write_text(assets.read_text()+'\n'+Path('oracle/adapter/plan.rs').read_text()+
        "\nimpl ImagePlan<'_, '_> {\n"+Path('oracle/value.rs').read_text()+'}\n'+
        '\nconst INPUTS:&[&str]=&['+values+'];\n'+Path('oracle/walk.rs').read_text())
    target=work/'fixtures.tsv'
    flow=work/'flow.tsv'
    flow.unlink(missing_ok=True)
    target.unlink(missing_ok=True)
    run('cargo','test','--offline','--locked','--manifest-path',root/'Cargo.toml','-p','exact-static-web','--lib','--','--exact','images_original::web_images_vectors','assets::web_images_flow_vectors','assets::web_images_cache_vectors',env=dict(os.environ,VECTORS=str(target),FLOW_VECTORS=str(flow)))
    return target.read_text()

if __name__=='__main__':
    os.environ['TMPDIR']=str((Path(os.environ['CARGO_TARGET_DIR'])/'web_images').resolve())
    def execute(*args,**kwargs): subprocess.run(args,check=True,**kwargs)
    print(len(harvest(Path(os.environ['TMPDIR']),execute)))
