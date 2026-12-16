"""Compare the same unmodified matrix test in stock and linked executables."""
from concurrent.futures import ThreadPoolExecutor
import json, os, re, subprocess
from pathlib import Path

def main():
    work=Path(os.environ['CARGO_TARGET_DIR'])/'web_modules'
    cargo=['cargo','test','--manifest-path',str(work/'stock-tree/Cargo.toml'),
           '--offline','--locked','-p','exact-static-web','--test','mechanism_matrix','--no-run']
    subprocess.run(cargo,check=True)
    report=dict(compiler_pin=os.environ['K_PIN'],rust_pin=os.environ['EXACT3_PIN'],runs=[])
    def run(kind,trace):
        base='stock-tree' if kind=='stock' else 'linked'
        args=['--exact','every_mechanism_and_pair_publishes','--show-output']
        env=dict(os.environ,RUST_TEST_THREADS='2',TMPDIR=str(work),
                 NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
        env.pop('MODULES_TRACE',None)
        env.pop('MODULES_SKIP',None)
        if trace:
            log=work/(kind+'-matrix.tsv')
            log.write_text('')
            env['MODULES_TRACE']=str(log)
        if kind=='stock':
            cmd=[*cargo[:-1],'--',*args]
        else:
            text=(work/'linked.log').read_text()
            exe=re.search(r'Running tests/mechanism_matrix\.rs \(([^\n]+)\)',text)[1]
            cmd=[exe,*args]
        result=subprocess.run(cmd,env=env,cwd=work/base/'web',stdout=subprocess.PIPE,
                              stderr=subprocess.STDOUT,text=True)
        output=result.stdout
        assert 'MATRIX mechanisms=' in output and 'test result:' in output,output[-700:]
        print(kind,trace,result.returncode,re.search(r'MATRIX .*',output)[0],flush=True)
        return dict(kind=kind,trace=trace,command=[arg.replace(str(work),'$TMPDIR') for arg in cmd],
                    exit=result.returncode,output=output[output.index('running 1 test'):].strip().splitlines())
    with ThreadPoolExecutor(max_workers=2) as pool:
        for trace in (False,True):
            report['runs'].extend(pool.map(lambda k:run(k,trace),('stock','linked')))
            Path('oracle/matrix-controls.json').write_text(json.dumps(report,indent=2)+'\n')
    raise SystemExit(int(any(t['exit'] for t in report['runs'])))

if __name__=='__main__': main()
