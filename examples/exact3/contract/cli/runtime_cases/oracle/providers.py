"""Stage public CLI joins and unchanged external K providers under the build root."""
import json,os,runpy,shutil,subprocess,sys
from pathlib import Path

def check_vendor():
    snap=max(Path('../../../base/snapshot').glob('[0-9][0-9][0-9]'))
    for f in Path('vendor/base').glob('*.lsrk'):
        assert f.read_bytes()==(snap/f.name).read_bytes(),f
        print(f,'matches',snap.name)
    for f in Path('vendor/syntax').rglob('*'):
        if f.is_file():
            orig=Path('../../syntax')/f.relative_to('vendor/syntax')
            if f.name=='view.lsrk': orig=Path('../../syntax/oracle/adapter/view.lsrk')
            assert f.read_bytes()==orig.read_bytes(), f
    for f in Path('vendor/types').glob('*'):
        folder='algebra' if f.name=='support.lsrk' else 'checks'
        assert f.read_bytes()==(Path('../../types')/folder/f.name).read_bytes(), f
    for f in Path('vendor/engine').glob('*.lsrk'):
        assert f.read_bytes()==(Path('../../../engine/core-engine/snapshot')/f.name).read_bytes()
    for f in Path('vendor/core').rglob('*.lsrk'):
        assert f.read_bytes()==(Path('../../../engine/core')/f.relative_to('vendor/core')).read_bytes()
    assert Path('vendor/viewport/sample.lsrk').read_bytes()==Path('../../../engine/core-engine/viewport/sample.lsrk').read_bytes()
    return snap.name

def syntax(steps):
    base=Path('vendor/base')
    syn=Path('vendor/syntax')
    paths=[base/(f+'.lsrk') for f in ['fields','text','radix','number']]+[syn/'shared.lsrk']
    groups=['lex']
    if steps: groups.extend(['tree','members','shared','cursor','steps'])
    for group in groups:
        folder=syn/group
        paths.extend(folder/f for f in (folder/'sources.txt').read_text().split())
    if steps: paths.append(syn/'view.lsrk')
    parts=[]
    for f in paths:
        s=f.read_text()
        if f.parent==base: s=s.replace('@export_abi\n','')
        if f.parent.name=='shared': s=s.replace('pub fn ','fn ')
        if f.name=='fields.lsrk': s=s.replace('pub record ','record ')
        if f.name=='number.lsrk' and f.parent==base: s=s.split('\n',1)[1]
        parts.append(s.expandtabs(2).rstrip()+'\n')
    return ''.join(parts)

def prepare(work,run,report):
    report['snapshot']=check_vendor()
    (work/'syntax.lsrk').write_text(syntax(True))
    engine(work)
    for f in Path('vendor/base').glob('*.lsrk'): shutil.copy(f,work)
    src='from "text.lsrk" import base_compare\nfrom "number.lsrk" import base_display\n'
    for name in ['support','args','cycles']:
        src+=(Path('vendor/types')/(name+'.lsrk')).read_text()+'\n'
    (work/'cycles.lsrk').write_text(src)
    run('projection_join',['python3','-B','oracle/join.py',work],cwd=Path('../projection'))
    root=Path('../proof').resolve()
    runpy.run_path(str(root/'oracle/join.py'))['join'](root,work)
    runpy.run_path(str(root/'oracle/queries.py'))['stage_queries'](root,work)
    run('locations_join',['python3','-B','oracle/check.py','build'],cwd=Path('../locations'),
        env=dict(os.environ,CARGO_TARGET_DIR=str(work)))
    for name in ['syntax','cycles','projection','proof','queries','engine']:
        print("Building",name,flush=True)
        data=json.loads(run("native_"+name,[os.environ['LASER'],'build',name+'.lsrk','--release','--lean',
                            '--emit-abi','abi','--static-lib','lib'+name+'.a','--json']))
        assert data["ok"] and data["verification_mode"]=="lean4"
        report[name]={k:data[k] for k in ('lean_total','lean_approved')}
        report[name]['residual']=data['lean_total']-data['lean_approved']

def local(work):
    shutil.copy('../shared.lsrk',work)
    shutil.copy('../shared/compile_call.lsrk',work)
    shutil.copy('driver.lsrk',work)
    shutil.copy('scene.lsrk',work)
    shutil.copy('preorder.lsrk',work)
    shutil.copy('vendor/base/text.lsrk',work)
    (work/'lookup.lsrk').write_text('from "text.lsrk" import base_validate\n'+Path('lookup.lsrk').read_text())


def engine(work):
    modules=['engine/harness','engine/snapshot','core/geometry/env','core/fonts/range','viewport/sample']
    types=Path('vendor/core/types.lsrk').read_text().splitlines()
    bounds,=(line for line in types if line.startswith('const CORE_OUT_OF_BOUNDS:'))
    (work/'engine.lsrk').write_text(bounds+'\n'+'\n'.join(Path('vendor/'+name+'.lsrk').read_text() for name in modules))
