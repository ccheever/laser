"""Isolated K checks for the handoff that still needs the entry producer."""
from pathlib import Path
import hashlib,json,os,re,shutil,subprocess,sys
from join_design import root,shared,build,join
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
    checked=exercise(work,(root/'oracle/loans.lsrk').read_text(),pin)
    provider=work/'provider'
    provider.mkdir(exist_ok=True)
    build(provider)
    params=provider/"params.lsrk"
    params.write_text(shared.reachable(params.read_text(),["cl_motion_tokens_and_var_tokens"]))
    shared.stage_forma(src,provider)
    for name in ('records.lsrk','builder.lsrk'):
        shutil.copyfile(src/'vendor/plan/shared'/name,provider/name)
    suite=(root/'oracle/providers.lsrk').read_text()
    checked['providers']=exercise(provider,suite,pin)
    checked['providers']['imports']={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(provider.glob('*.lsrk')) if p.name!='suite.lsrk'}
    color=work/'color'
    color.mkdir(exist_ok=True)
    for name in ('scale_ops.lsrk','types.lsrk'):
        shutil.copyfile(provider/name,color/name)
    checked['color']=exercise(color,(root/'oracle/colors.lsrk').read_text(),pin)
    checked['color']['imports']={n:hashlib.sha256((color/n).read_bytes()).hexdigest() for n in ('scale_ops.lsrk','types.lsrk')}
    checked['preview']=preview(work/'preview',pin)
    (work/'evidence.json').write_text(json.dumps(checked,indent=2)+'\n')

def preview(work,pin):
    work.mkdir(exist_ok=True)
    src=root.parent
    build(work)
    shared.stage_row_check(src,work)
    shutil.copyfile(src/'shared/row_check.lsrk',work/'row_check.lsrk')
    text=join.import_records(join.library()+'\n'+join.joined(root/'scan_fonts.lsrk'))
    body=shared.reachable(text,['cl_theme_scan_fonts','cl_theme_scan_font_row'])
    imports=next(line for line in (root/'imports.txt').read_text().splitlines() if line.startswith('from "font_ops'))
    (work/'snapshot.lsrk').write_text(imports+'\n'+body.replace('@export_abi\n','').replace('pub fn base_', 'fn base_'))
    report=exercise(work,(root/'oracle/row_preview.lsrk').read_text(),pin)
    report['imports']={n:hashlib.sha256((work/n).read_bytes()).hexdigest() for n in
        ('row_ops.lsrk','row_check.lsrk','font_ops.lsrk','snapshot.lsrk','types.lsrk')}
    return report

def exercise(work,suite,pin):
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
    return report

if __name__=='__main__':
    main()
