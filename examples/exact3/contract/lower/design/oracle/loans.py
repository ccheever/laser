"""Isolated K checks for the handoff that still needs the entry producer."""
from pathlib import Path
import hashlib,json,os,re,shutil,subprocess,sys
from join_design import root,shared
from test_report import checked_tests
from tool_identity import identity,require_unchanged

def main():
    pin=identity()
    work=Path(os.environ['CARGO_TARGET_DIR'])/'lower_design_loans'
    work.mkdir(parents=True,exist_ok=True)
    src=root.parent
    for key in shared.CHECKED_MODULES:
        path=src/'vendor'/(key+'.lsrk')
        shutil.copyfile(path,work/path.name)
    shared.stage_expressions(src,work)
    shared.stage_scan(src,work)
    for name in 'locals occurrences checked_job typed facts scope_walk font_store scans'.split():
        shutil.copyfile(src/'shared'/(name+'.lsrk'),work/(name+'.lsrk'))
    suite=(root/'oracle/loans.lsrk').read_text()
    (work/'suite.lsrk').write_text(suite)
    names=set(re.findall(r'^pub fn (test_cl_design_\w+)\(',suite,re.M))
    def run(log,args):
        proc=subprocess.run(args,cwd=work,capture_output=True,text=True)
        output=proc.stdout+proc.stderr
        (work/(log+'.log')).write_text(output)
        if proc.returncode:
            raise SystemExit(output[-1500:])
        return output
    laser=os.environ['LASER']
    native=run('test',[laser,'test','suite.lsrk','--json'])
    if checked_tests(native,'suite.lsrk')!=names: raise SystemExit('different loan cases')
    args=[laser,'build','suite.lsrk','--release','--lean','--target=wasm32']
    for name in sorted(names): args+=['--wasm-export','laser_'+name]
    run('build',args)
    print(run('wasm',['node',str(root/'oracle/wasm.js'),str(len(names))]),flush=True)
    require_unchanged(pin,'design loan checks')
    report=dict(pin,tests=sorted(names),wasm=len(names),source_sha256=hashlib.sha256(suite.encode()).hexdigest())
    (work/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')

if __name__=='__main__':
    main()
