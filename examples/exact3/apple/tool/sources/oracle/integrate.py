"""Unmodified Rust cases in an isolated workspace. Keep all stock failures."""
import hashlib
import os
import platform
import re
import shutil
import subprocess
from pathlib import Path

adapter=Path('oracle/adapter')

def setup(work):
    tree=Path(os.environ['RUST_TREE']).resolve()
    ref=work/'reference'
    assert not tree.is_relative_to(ref)
    if not (ref/'.git').is_dir():
        shutil.copytree(tree,ref,symlinks=True,dirs_exist_ok=True,
                        ignore=shutil.ignore_patterns('.git','target'))
        subprocess.run(['git','init','-q'],cwd=ref,check=True)
    target=ref/'apple/tool'
    for p in ['build.rs','src/at_sources.rs','src/source_views.rs']:
        (target/p).unlink(missing_ok=True)
    for p in ['lib.rs','build/images.rs','build/vectors.rs','build/scene_headers.rs']:
        shutil.copy2(tree/'apple/tool/src'/p,target/'src'/p)
    for row in Path('coverage.csv').read_text().splitlines()[1:]:
        p=row.split(',')[0]
        assert (ref/p).read_bytes()==(tree/p).read_bytes()
    return ref

def suite(work,ref,name,package,targets,filters):
    home=work/'home'
    home.mkdir(exist_ok=True)
    env=os.environ.copy()
    env.setdefault('CARGO_HOME',str(Path.home()/'.cargo'))
    env.setdefault('RUSTUP_HOME',str(Path.home()/'.rustup'))
    env.update(HOME=str(home),CARGO_TARGET_DIR=str(work/'linked'),AT_SOURCES_DIR=str(work/'k'),
               CLANG_MODULE_CACHE_PATH=str(home/'clang'),SWIFT_MODULECACHE_PATH=str(home/'swift'),
               TMPDIR=str(work.parent.parent))
    cmd=['cargo','test','--offline','--locked','-p',package,*targets,'--','--test-threads=1',*filters]
    path=work/(name+'.log')
    with path.open('w') as f:
        r=subprocess.run(cmd,cwd=ref,env=env,stdout=f,stderr=subprocess.STDOUT)
    text=path.read_text(errors='replace')
    rows=re.findall(r'^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; .*? (\d+) filtered out',text,re.M)
    if '--lib' in cmd: rows=rows[-1:]
    totals={k:sum(int(row[i]) for row in rows) for i,k in enumerate(['passed','failed','ignored','filtered'])}
    failures=re.findall(r'^test (.+) \.\.\. FAILED$',text,re.M)
    named=re.findall(r'^test (.+) \.\.\. ok$',text,re.M)
    print(name,r.returncode,totals,failures,flush=True)
    if not rows or r.returncode and not failures: print(text[-1500:],flush=True)
    report=dict(command=' '.join(cmd),exit=r.returncode,suites=len(rows),**totals,failures=failures,
                passed_names_sha256=hashlib.sha256('\n'.join(sorted(named)).encode()).hexdigest())
    if r.returncode:
        report['output']=text[-2500:].replace(str(work),'$WORK')
    return report

def suites(work,ref,tag):
    def run(suffix,pkg,opts,flags=()):
        return suite(work,ref,tag+'-'+suffix,pkg,opts,flags)
    tool='exact-apple-tool'
    data={'lib':run('lib',tool,['--lib'],['--skip','terminating_an_exited_process_is_done_and_a_refused_signal_is_not']),
          'assigned':run('assigned',tool,['--no-fail-fast','--test','images','--test','image_load','--test','image_resident','--test','vectors'],['--skip','network::'])}
    if platform.system()=='Darwin':
        data['dependent']=run('dependent','exact-macos',['--no-fail-fast'])
    return data

def install(work,ref):
    folder=work/'k'
    tool=ref/'apple/tool'
    src=tool/'src'
    env=dict(os.environ,AT_SOURCES_ABI=str(folder/'abi/sources.rs'))
    subprocess.run(['rustc','--edition=2021','-O',adapter/'edges.rs','-L','native='+str(folder),
                    '-l','static=sources','-o',folder/'edges'],check=True,env=env)
    edge=subprocess.check_output([folder/'edges'])
    assert edge==(ref/'apple/image-pipeline/ImageEdges.swift').read_bytes()
    (folder/'edges.swift').write_bytes(edge)
    shutil.copyfile(adapter/'build.rs',tool/'build.rs')
    shutil.copyfile(adapter/'bridge.rs',src/'at_sources.rs')
    (src/'source_views.rs').write_text('#![allow(dead_code)]\n'+(folder/'views.in').read_text())
    with (src/'lib.rs').open('a') as lib:
        lib.write('\nmod at_sources;\nmod source_views;\n')
    for name,parts in [('scene_headers',['catalogue','scene']),('images',['images']),('vectors',['vectors'])]:
        path=src/'build'/(name+'.rs')
        stock=path.read_text()
        keep=stock[stock.index('#[cfg(test)]'):] if '#[cfg(test)]' in stock else ''
        body='\n'.join((adapter/(p+'.rs')).read_text() for p in parts)
        path.write_text(body+'\n'+keep)
        assert path.read_text().endswith(keep)
