from pathlib import Path
import collections,sys,subprocess,re,os,json,shutil

def counts(text):
    # Some fixtures include a nested libtest failure in their diagnostics.
    # Count only the final result of each top-level Cargo test executable.
    sections=re.split(r'(?m)(?=^     Running (?:unittests|tests/|benches/)|^   Doc-tests )',text)
    rows=[]
    for section in sections:
        matches=re.findall(r'^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;',section,re.M)
        if matches: rows.append(matches[-1])
    result={key:sum(map(int,vals)) for key,vals in zip(['passed','failed','ignored'],zip(*rows))}
    result['targets']=len(rows)
    return result

def cargo_path(work):
    # Browser fixture helpers start Cargo themselves from Bun.
    directory=work/'offline-bin'
    directory.mkdir(exist_ok=True)
    path=directory/'cargo'
    path.write_text('#!/usr/bin/env python3\nimport os,sys\ncargo='+repr(shutil.which('cargo'))+'''
args=sys.argv[1:]
if args and args[0] in ('test','build','run','check'):
    extra=[flag for flag in ['--offline','--locked'] if flag not in args]
    args[1:1]=extra
os.execv(cargo,[cargo,*args])
''')
    path.chmod(0o755)
    return str(directory)+os.pathsep+os.environ['PATH']


def integrate(tree,work,report):
    prefix=(['sandbox-exec','-p','(version 1)(allow default)(deny network* (local ip) (remote ip))']
            if sys.platform=='darwin' else ['python3',str(Path('oracle/offline.py').resolve())])
    report['network']='IP sockets denied'
    report['integrated']={}
    trace=work/'calls.tsv'
    for package in ['exact-static-web','exact-web-routes-check']:
        trace.write_text('')
        env=dict(os.environ,PATH=cargo_path(work),CARGO_NET_OFFLINE="true",WEB_OUTPUT_TRACE=str(trace),NODE_OPTIONS='--require="'+str(Path('oracle/tempdir.cjs').resolve())+'"')
        cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p',package,'--','--test-threads=2']
        report['commands'].append(' '.join(cmd))
        log=work/(package+'.log')
        with log.open('w') as out:
            code=subprocess.run(prefix+cmd,cwd=tree,env=env,stdout=out,stderr=subprocess.STDOUT).returncode
        text=log.read_text(errors='replace')
        result=counts(text)
        calls=collections.Counter()
        named=collections.defaultdict(collections.Counter)
        seen=set()
        for line in trace.read_text().splitlines():
            case,entry,total=line.rsplit('\t',2)
            count=int(total)
            if case.startswith(('hello_without_delivery_config','opt_in_web_delivery_integrates','p9_comparison',
                                'every_mechanism_and_pair','agent_manifest_tests::','output::')):
                named[case][entry]+=count
            seen.add(case)
            calls[entry]+=count
        result.update(exit=code,selected_tests=named,calls=dict(sorted(calls.items())),reached_names=len(seen))
        if code:
            path=Path('oracle')/(package+'.txt')
            sections=re.split('(?m)(?=^ +(?:Running |Doc-tests ))',text)
            failures=''.join(p for p in sections if 'test result: FAILED' in p or 'error:' in p)
            failure=failures or text
            failure=re.sub(r'(?m)^test [^\n]+ \.\.\. (?:ok|ignored[^\n]*)\n','',failure)
            failure=failure.replace(str(work),'$TMPDIR').replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR')
            failure=failure.replace(str(Path.cwd()),'$GROUP').replace(str(Path.home()),'$HOME')
            path.write_text('\n'.join(line.rstrip() for line in failure.splitlines()).strip()+'\n')
            result.update(output=str(path))
        print(package,result,flush=True)
        report['integrated'][package]=result
        (work/'integration.json').write_text(json.dumps(report['integrated'],indent=2))
if __name__=='__main__':
    work=Path(os.environ['TMPDIR'])
    integrate(work/'reference',work,dict(commands=[]))
