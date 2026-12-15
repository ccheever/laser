from pathlib import Path
import collections,sys,subprocess,re,os,json

def integrate(tree,work,report):
    prefix=(['sandbox-exec','-p','(version 1)(allow default)(deny network* (local ip) (remote ip))']
            if sys.platform=='darwin' else ['python3',str(Path('oracle/offline.py').resolve())])
    report['network']='IP sockets denied'
    report['integrated']={}
    trace=work/'calls.tsv'
    for package in ['exact-static-web','exact-web-routes-check']:
        trace.write_text('')
        env=dict(os.environ,WEB_OUTPUT_TRACE=str(trace),NODE_OPTIONS='--require="'+str(Path('oracle/tempdir.cjs').resolve())+'"')
        cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p',package,'--','--test-threads=2']
        report['commands'].append(' '.join(cmd))
        log=work/(package+'.log')
        with log.open('w') as out:
            code=subprocess.run(prefix+cmd,cwd=tree,env=env,stdout=out,stderr=subprocess.STDOUT).returncode
        text=log.read_text(errors='replace')
        rows=re.findall(r'^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;',text,re.M)
        result={key:sum(map(int,vals)) for key,vals in zip(['passed','failed','ignored'],zip(*rows))}
        calls=collections.Counter()
        seen=set()
        for line in trace.read_text().splitlines():
            case,entry=line.rsplit('\t',1)
            seen.add(case)
            calls[entry]+=1
        result.update(exit=code,targets=len(rows),calls=dict(sorted(calls.items())),reached_names=len(seen))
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
