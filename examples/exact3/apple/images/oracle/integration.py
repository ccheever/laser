"""Cargo resolves the unmodified graph. Re-link only this crate and its caller."""
from pathlib import Path
import json, os, re, shutil, subprocess

images='exact-apple-images'
dependent='exact-apple-development'
deps='exact_image_api exact_apple_session exact_apple_inputs exact_engine_api exact_scene=exact_scene_images exact_core_scene=exact_scene serde_json'
devdeps='contract exact_core_engine'
development='exact_style exact_apple_session exact_apple_images exact_engine_api exact_scene exact_session_host exact_loader serde_json exact_core_engine exact_plan exact_schema sha2'

def extern(libs,names):
    flags=[]
    for pair in names.split():
        name,_,lib=pair.partition('=')
        flags.extend(['--extern',name+'='+str(libs[lib or name])])
    return flags

def artifacts(run,tree,native):
    cmd=['cargo','test','--offline','--locked','-p',images]
    if native:
        cmd.extend(['-p',dependent,'--features',images+'/reports'])
        os.environ['RUSTFLAGS']='--cfg exact_native'
    else:
        os.environ.pop('RUSTFLAGS',None)
    result=run(*cmd,'--no-run','--message-format=json',cwd=tree)
    paths=set()
    libs={}
    for line in result.splitlines():
        item=json.loads(line)
        if item['reason']!='compiler-artifact': continue
        for path in item['filenames']:
            if path.endswith(('.rlib','.so','.dylib')):
                paths.add(Path(path).parent)
                libs[item['target']['name']]=path
    flags=['rustc','--edition=2021','-Awarnings',*[f'-Ldependency={p}' for p in sorted(paths)]]
    if native: flags+=['--cfg','exact_native']
    return cmd,flags,libs

def results(log):
    tests=sorted(re.findall(r'^test ([^ ]+) \.\.\. (ok|ignored)',log,re.M))
    assert tests and 'FAILED' not in log,log[-500:]
    return tests

def stage(tree,work):
    site=work/'apple/images'
    shutil.copytree(tree/'apple/images',site)
    for folder in ['src','tool']:
        (site.parent/folder).symlink_to(tree/'apple'/folder,target_is_directory=True)
    return site

def integrated(run,work,tree,site,native):
    cmd,flags,libs=artifacts(run,tree,native)
    stock=results(run(*cmd,'--','--test-threads=1',cwd=tree))
    folder=work/('native' if native else 'default')
    folder.mkdir()
    os.environ['CARGO_MANIFEST_DIR']=str(tree/'apple/images')
    os.environ['OUT_DIR']=str(work/'adapter_out')
    args=[*flags,'--crate-name','exact_apple_images','-L',work,'-lstatic=images','-lstatic=store',
          *extern(libs,deps),site/'src/lib.rs']
    if native: args+=['--cfg','feature="reports"']
    run(*args,'--test',*extern(libs,devdeps),'-o',folder/'suite')
    actual=results(run(folder/'suite','--test-threads=1',cwd=tree/'apple/images'))
    counts={'images':sum(t=='ok' for _,t in actual),'ignored':sum(t=='ignored' for _,t in actual)}
    if native:
        lib=folder/'libexact_apple_images.rlib'
        run(*args,'--crate-type=rlib','-o',lib)
        libs['exact_apple_images']=lib
        for name,source,uses,manifest in [
            ('gestures',site/'tests/gesture_reorder_abi.rs',deps+' exact_apple_images',tree/'apple/images'),
            ('development',tree/'apple/development/src/lib.rs',development,tree/'apple/development')]:
            os.environ['CARGO_MANIFEST_DIR']=str(manifest)
            run(*flags,'--test',source,*extern(libs,uses),'-L',work,'-o',folder/name)
            other=results(run(folder/name,'--test-threads=1',cwd=manifest))
            counts[name]=sum(t=='ok' for _,t in other)
            assert counts[name]>0
            actual.extend(other)
    assert sorted(actual)==stock,(set(stock)-set(actual),set(actual)-set(stock))
    return counts
