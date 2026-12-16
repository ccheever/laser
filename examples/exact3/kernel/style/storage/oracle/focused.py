"""Small test graph for fault detection and standalone Wasm replay."""
import json
import sys
import hashlib
import shutil
from pathlib import Path
joined=sys.argv[1:]==['--joined']
if joined: sys.argv.pop()
from driver import c,here,start
from run import code,focused


def check():
    if joined:
        c.work.mkdir(exist_ok=True,parents=True)
    else:
        start()
        # The production join flattens imports. Also typecheck the public
        # records and calls through the sibling files the lead publishes.
        folder=c.work/'storage-imports'
        folder.mkdir(exist_ok=True)
        for group,names in [('shared',('types','props')),('storage',('fields','inherit','snapshot','relative'))]:
            for name in names:
                shutil.copy(Path(group)/(name+'.lsrk'),folder)
        # The complete relative bundle also includes KsRelativeEntry,
        # already imported through types.lsrk. Select only our setter.
        from focus import focus
        api=folder/'api.lsrk'
        c.run(sys.executable,'-B','shared/vendor.py',api,'relative')
        marker='\n// storage setter import\n'
        api.write_text(focus(api.read_text()+marker,marker,'ks_style_props_set_resolved'))
        (folder/'projection.lsrk').write_text(
            'from "props.lsrk" import KsPropertySnapshot, KsStoredProperty, ks_props_find\n'
            'from "types.lsrk" import KsRowValue\n'+Path('shared/linked/projection.lsrk').read_text())
        shutil.copy(here/'resolved.lsrk',folder)
        for name in ('snapshot','relative','resolved'):
            c.run(c.laser,'check',folder/(name+'.lsrk'))
        for entry,provider in [('file','build_files'),('diagnostic','dispatch'),('typed','equivalence relative')]:
            client=folder/entry
            client.mkdir(exist_ok=True)
            c.run(sys.executable,'-B','shared/vendor.py',client/'api.lsrk',*provider.split())
            shutil.copy(here/(entry+'.lsrk'),client)
            c.run(c.laser,'check',client/(entry+'.lsrk'))
        from contract import check_index
        shutil.copy(here/'oracle/contract.lsrk',folder)
        c.stage['inherited_contract']=check_index(folder,c)
    body=code()
    tests=focused()
    if not joined:
        from facade import replay
        extra,fixture=replay()
        body+='\n'+extra
        tests+='\n'+fixture
    c.stage=c.report['rung1']
    src=c.work/'storage.lsrk'
    src.write_text(body)
    c.stage['sha256']=hashlib.sha256(body.encode()).hexdigest()
    c.verify(src,'native64')
    c.stage=c.report['rung2']
    c.stage['test_sha256']=hashlib.sha256(tests.encode()).hexdigest()
    result=c.writers.mutation_pass(here/'oracle',body,tests,c.run,c.laser,c.arms,c.work)
    if not joined:
        jobs=[]
        for name,a,b in [('subtitle','if subtitle and sc_has','if not subtitle and sc_has'),
                         ('format','relative timer countdown','relative timer countup')]:
            assert body.count(a)==1
            path=c.work/('fault_'+name+'.lsrk')
            path.write_text(body.replace(a,b)+'\n'+tests)
            jobs.append((name,path))
        result['refused']+=c.writers.refuse(jobs,c.run,c.laser,c.arms)
    c.stage.update(result)
    print('storage replay',result,flush=True)
    if joined:
        (here/'joined.json').write_text(json.dumps(c.stage,indent=2)+'\n')
        return
    c.stage=c.report['wasm32']
    c.verify(src,'wasm32')
    wasm=c.work/'storage.wasm'
    c.run(c.laser,'build',c.work/'group_control.lsrk','--release','--lean','--target=wasm32','-o',wasm,'--json')
    c.stage['tests']=json.loads(c.run('node','oracle/wasm.mjs',wasm))
    assert len(c.stage['tests'])==result['tests']


if __name__=='__main__':
    try:
        check()
    except Exception as error:
        c.report['failures'].append(str(error))
        raise
    finally:
        (c.work/'focused.json').write_text(json.dumps(c.report,indent=2)+'\n')
