from pathlib import Path
import os,shutil
env=os.environ
work=Path(env["TMPDIR"]).resolve()
def assemble():
    from region_wire import wire
    assert wire()==Path('support/delivered-wire.lsrk').read_text()
    shared=Path(env.get('WINDOWS_SHARED','../shared')).resolve()
    files=[Path(line) for line in Path("order").read_text().splitlines()]
    shutil.copy(os.environ.get('WINDOWS_TYPES','../types.lsrk'),work)
    for f in Path("vendor/base").glob("*.lsrk"): shutil.copy(f,work)
    facts=Path(os.environ.get('WINDOWS_FACTS','../facts'))
    shutil.copy(facts/'vendor/base/006/digest.lsrk',work)
    # Prefix the same unchanged siblings as the lead's combined module.
    for name in (facts/'order').read_text().splitlines():
        if name!='vendor/base/006/text.lsrk': files.append(facts/name)
        if name=='plan.lsrk': break
    files.append(shared/'plan_view.lsrk')
    files.append(shared.parent/'active/walk.lsrk')
    imports=[]
    body=[]
    for path in files:
        source=path.read_text()
        if path.name=='walk.lsrk':
            # The active group's unrelated predicates depend on auth.
            source=source[:source.index('@export_abi\npub fn web_active_depends')]+source[source.index('fn web_active_visited'):]
        for line in source.splitlines():
            if any(line.startswith('from "'+name+'.lsrk"') for name in ('text','fields','number','plan','plan_view','walk')): continue
            (imports if line.startswith('from "') else body).append(line)
    return '\n'.join(list(dict.fromkeys(imports))+body)+'\n'

def tests(stage):
    from replay import vectors,height,diagnostics,metrics
    import grouped,ratchets,admission
    lines=Path('oracle/cold.tsv').read_text().splitlines()
    stage['cold_vectors']=len(lines)
    code='pub fn test_web_cold() -> bool:\n'
    for line in lines:
        p,h,n,expected=line.split()
        code+=f'\tif web_window_cold_count(pitch: f64_from_bits({p}), port: f64_from_bits({h}), count: {n})!={expected}: return false\n'
    return code+'\treturn true\n'+Path('oracle/reach_tests.lsrk').read_text()+admission.replay(stage)+vectors(stage)+grouped.replay(stage)+height(stage)+diagnostics(stage)+metrics(stage)+ratchets.replay(stage)+Path('oracle/policy.lsrk').read_text()+''.join('\n'+p.read_text() for p in sorted(Path('oracle/boundary').glob('*.lsrk')))+''.join('\n'+p.read_text() for p in sorted(Path('repro').glob('*.lsrk')))

