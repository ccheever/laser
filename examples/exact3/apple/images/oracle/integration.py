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

def native_reference(tree,commands):
    """Record the upstream compile failure separately from passing configurations."""
    cmd=['cargo','test','--offline','--locked','--no-run','-p',images]
    commands.append('RUSTFLAGS="--cfg exact_native" (in $RUST_TREE) '+' '.join(cmd))
    p=subprocess.run(cmd,cwd=tree,capture_output=True,text=True,
                     env=dict(os.environ,RUSTFLAGS='--cfg exact_native'))
    codes=re.findall(r'^error\[(E\d+)\]',p.stderr,re.M)
    if not p.returncode:
        raise RuntimeError('Native reference now builds. Add it to the integration matrix.')
    if set(codes)!={'E0308','E0502'} or 'input_order_tests.rs' not in p.stderr or 'navigation_tests.rs' not in p.stderr:
        raise RuntimeError(p.stderr[-3000:])
    print('Upstream native without reports failed:',codes,flush=True)
    return dict(status='failed',exit=p.returncode,diagnostics=codes,output='oracle/native-errors.txt')

def bypass(run,work,site,tree):
    """A nonexecuting scroll adapter must fail the real test, not just a link."""
    _,flags,libs=artifacts(run,tree,False)
    original=(site/'src/lib.rs').read_text()
    changed=re.sub(r'let action=k::aim_scroll_step\([^;]+;', 'let action=0;', original)
    assert changed!=original
    path=site/'src/skipped.rs'
    path.write_text(changed)
    os.environ['CARGO_MANIFEST_DIR']=str(tree/'apple/images')
    exe=work/'negative'
    run(*flags,'--test','--crate-name','exact_apple_images','-L',work,'-lstatic=images','-lstatic=store',
        *extern(libs,deps+' '+devdeps),path,'-o',exe)
    test='scroll_tests::image_scrollend_batch_keeps_surviving_targets_only'
    p=subprocess.run([exe,'--exact',test],capture_output=True,text=True,cwd=tree/'apple/images')
    assert p.returncode and test+' ... FAILED' in p.stdout,(p.stdout,p.stderr)
    return test

def ignored(tree,work,commands):
    """Compare both opt-in failures verbatim after dropping variable paths and thread IDs."""
    runs=[['cargo','test','--offline','--locked','-p',images,'--lib','--'],[str(work/'default/suite')]]
    saved=Path('oracle/ignored-errors.txt').read_text()
    for cmd in runs:
        cmd+=['--ignored','--test-threads=1']
        commands.append(' '.join(cmd).replace(str(work),'$BUILD'))
        p=subprocess.run(cmd,cwd=tree/'apple/images',capture_output=True,text=True)
        report=p.stdout[p.stdout.index('running 2 tests'):].split('test result:')[0].strip()
        report=re.sub(r' \(\d+\) panicked',' panicked',report.replace(str(work)+'/',''))
        assert p.returncode==101 and report==saved.strip(),p.stdout[-2000:]
    return dict(status='failed',rust=2,mixed=2,output='oracle/ignored-errors.txt')
