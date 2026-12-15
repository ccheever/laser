"""Redirect test calls to recording traits, leaving both libraries unchanged."""
import hashlib,json,os,re,shutil
from pathlib import Path

def capture(run,s,here,game,target,e):
    folder=s/'trace'
    folder.mkdir(exist_ok=True)
    tests=game/'collide/rigid/tests'
    witness=(tests/'common/script.rs').read_text().replace('struct Digest(u64)','pub struct Digest(pub u64)').replace('    fn part(', '    pub fn part(')
    (folder/'witness.rs').write_text(witness)
    shutil.copyfile(here/'oracle/capture.rs',folder/'capture.rs')
    suites=[]
    for file in tests.rglob('*.rs'):
        text=file.read_text()
        text=re.sub(r'(\bsource(?:\([^)]*\))?\s*)\.revise\(',r'\1.traced_revise(',text)
        for method in ['reach','reach_with','approach_with','observe_with','observe','list','part','cells']:
            text=re.sub(r'(?<!\bd)(?<!self)\.'+method+r'\((?!\)|list\(|exact_game_tiles::)', '.traced_'+method+'(',text)
        text+='\nuse crate::capture::*;\n'
        if file.parent==tests:
            suites.append(file.stem)
            text+='mod capture;\n#[allow(dead_code)] mod witness;\n'
        dest=folder/file.relative_to(tests)
        dest.parent.mkdir(exist_ok=True)
        dest.write_text(text)
    frames={}
    packets={}
    os.environ["CARGO_PKG_NAME"]="exact-game-rigid-source"
    for name,base,work in [('rust',target,game),('k',s/'target',s/'overlay/game')]:
        packages=['core','tiles','rigid-source']
        from artifacts import build_flags
        flags=build_flags(run,work,base,packages)
        binary=folder/f'{name}_refusals'
        run('rustc','--test','--edition=2021','-Copt-level=2','-Cdebug-assertions=yes','-Coverflow-checks=yes',*flags,here/'oracle/refusals.rs','-o',binary,cwd=game)
        log=run(binary,'--test-threads=1','--show-output')
        cases=sorted(re.findall(r'^test (\S+) \.\.\. ok$',log,re.M))
        passed=int(re.search(r'test result: ok\. (\d+) passed',log)[1])
        assert cases and len(cases)==passed,log
        if name=='rust': expected_cases=cases
        else: assert cases==expected_cases,(cases,expected_cases)
        e.setdefault('refusals',{})[name]=passed
        times={}
        for size,ns in re.findall(r'^list_ns (\d+) (\d+)$',log,re.M):
            times.setdefault(size,[]).append(int(ns))
        assert times
        e.setdefault('disjoint_list_ns',{})[name]=times
        for suite in sorted(suites):
            binary=folder/f'{name}_{suite}'
            run('rustc','--test','--edition=2021','-Copt-level=2','-Cdebug-assertions=yes','-Coverflow-checks=yes',*flags,folder/f'{suite}.rs','-o',binary,cwd=game)
            out=folder/name/suite
            if out.exists():shutil.rmtree(out)
            out.mkdir(parents=True)
            os.environ['RIGID_TRACE']=str(out)
            log=run(binary,'--test-threads=1')
            count=int(re.search(r'test result: ok\. (\d+) passed',log)[1])
            assert len(list(out.iterdir()))==count,(name,suite,count,len(list(out.iterdir())))
            for path in sorted(out.iterdir()):
                data=path.read_bytes()
                assert data
                key=suite+'/'+path.name
                if name=='rust':
                    rows=[line[7:] for line in data.decode().splitlines() if line.startswith("vector ")]
                    assert rows,key
                    packets.update(dict.fromkeys(rows))
                    frames[key]=[len(rows),data.count(b'\n'),hashlib.sha256(data).hexdigest()]
                else:
                    assert data==(folder/'rust'/key).read_bytes(),key
    (s/'cases.json').write_text(json.dumps(frames,indent=2)+'\n')
    e['trace']={'cases':len(frames),'events':sum(n for _,n,_ in frames.values()),'test_vectors':sum(n for n,_,_ in frames.values()),'distinct_test_vectors':len(packets),'matched':True}
    print(e['trace'])
    (s/'harvest.txt').write_text('\n'.join(packets)+'\n')
