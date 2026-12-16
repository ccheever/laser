"""Observe the original Python fixture, stopping at its compiler handoff."""
import ast,hashlib,json,os,re,runpy,sys,tempfile
from pathlib import Path
from patches import make

class Handoff(Exception):
    pass

def collect(rust,work):
    path=rust/'apple/tool/tests/list/row_recycle'
    wrapper=path/'xcrun.py'
    test=path.with_suffix('.rs').read_text()
    cases=ast.literal_eval(test.split('let cases = ')[1].split(';')[0])
    names=re.findall(r'swift_dir.join\("([^"]+)"\)',test)
    links=[json.loads(s) for s in re.findall(r'"[^"]*func attachAcceptanceSuites\(\) [^"]*"',test)]
    assert len(cases)==13 and len(names)==7 and len(links)==2
    vectors={}
    manifest=[]
    def event(frame,op,value):
        if op!='call' or frame.f_code.co_filename!=str(wrapper): return
        if frame.f_code.co_name=='run_xcrun': raise Handoff
        if frame.f_code.co_name!='edit': return
        data=frame.f_locals
        name=data['name']
        text=frame.f_globals['original'][name].read_text()
        for old,new in data['changes']:
            count=text.count(old)
            assert count<=1
            after=text.replace(old,new) if count else None
            row=[name,text,old,new,True,after]
            digest=hashlib.sha256(json.dumps(row).encode()).hexdigest()
            vectors[digest]=row
            edits.append(digest)
            if not count: return
            text=after
        outputs[name]=text
    argv=sys.argv
    old_env=os.environ.copy()
    try:
        for i,(mode,seed) in enumerate([('','')]+cases):
            with tempfile.TemporaryDirectory(dir=work) as temp:
                tmp=Path(temp)
                link=tmp/'Links.swift'
                link.write_text(links[int(i>0)])
                sources=[rust/'apple/swift'/name for name in names]
                if i==0:
                    sources=[tmp/'RowRecycle.swift']
                    sources[0].write_text('struct Dummy {}\n')
                (tmp/'out').mkdir()
                sys.argv=[str(wrapper),'--sdk','iphonesimulator','swiftc',str(link),*map(str,sources),'-o',str(tmp/'out/Hello')]
                os.environ.pop('EXACT_ROW_RECYCLE_CONFIG',None)
                os.environ.update(EXACT_ROW_RECYCLE_FIXTURES=str(path),EXACT_ROW_RECYCLE_MODE=mode,EXACT_ROW_RECYCLE_SEED=seed)
                edits,outputs=[],{}
                refusal=None
                sys.setprofile(event)
                try:
                    runpy.run_path(str(wrapper))
                    raise ValueError('missing handoff')
                except Handoff:
                    assert i>0
                except SystemExit as e:
                    refusal=str(e)
                    assert 'expected one row-recycle anchor' in refusal,refusal
                    if i==0: assert refusal.startswith('RowRecycle.swift:')
                finally:
                    sys.setprofile(None)
                staged=tmp/'row-recycle-probe'
                assert outputs=={p.name:p.read_text() for p in staged.glob('*.swift')}
                manifest.append(dict(mode=mode,seed=seed,expected_success=i>0,refusal=refusal,edits=edits))
    finally:
        sys.argv=argv
        os.environ.clear()
        os.environ.update(old_env)
    return manifest,list(vectors.values())

def check(rust,work,run,laser,native,update=False):
    manifest,rows=collect(rust,work)
    path=Path('oracle/anchors.json')
    if update: path.write_text(json.dumps(manifest,indent=2)+'\n')
    assert json.loads(path.read_text())==manifest
    tests=make(rows).removesuffix(Path('oracle/patch_misuse.lsrk').read_text())
    (work/'anchors.lsrk').write_text(Path('patch.lsrk').read_text()+tests)
    cmd=[laser,'test','anchors.lsrk','--json','--pilot-fuel','200000000']
    result=json.loads(run(cmd,env=native))
    assert result['ok'] and result['passed']==len(rows)>0
    assert [(e['path'],e['status']) for e in result['entries']]==[('anchors.lsrk','complete')]
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    info=dict(command=['laser',*cmd[1:]],passed=len(rows),arms=result['arms'],cases=len(manifest),
              unexpected_refusals=[c['refusal'] for c in manifest if c['expected_success'] and c['refusal']],
              occurrences=sum(len(case['edits']) for case in manifest))
    print(info,flush=True)
    return info

if __name__=='__main__':
    import check as runner
    check(runner.rust,runner.work,runner.run,runner.laser,runner.native,runner.mode==['harvest'])
