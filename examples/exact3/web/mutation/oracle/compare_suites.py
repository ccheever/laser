"""Contrast adapter failures with the untouched crate, using the same offline runner."""
from pathlib import Path
import json,os,re,shutil,subprocess,sys
from suites import offline,totals

def collect(path):
    data=path.read_text()
    result=totals(data)
    result['failed_targets']=sorted(set(re.findall(r'(?m)^error: test failed, to rerun pass .+? --test ([^\s\x60]+)',data)))
    return result

def diagnostic(path):
    data=path.read_text()
    reports=[]
    for match in re.finditer(r"(?m)^thread '([^']+)' .*?panicked at ([^\n]+)\n([^\n]+)",data):
        name,where,reason=match.groups()
        reports.append(f'{name} ({where})\n{reason[:300]}')
    reports+=re.findall(r'(?m)^error: .{1,140}$',data)
    reports+=re.findall(r'(?m)^test result: FAILED\..*$',data)
    text='\n'.join(reports)
    for key in ['TMPDIR','CARGO_TARGET_DIR','RUST_TREE','HOME']:
        if os.environ.get(key):text=text.replace(os.environ[key],'$'+key)
    return text

def contrast(work):
    tree=work/'stock'
    if not tree.exists():
        shutil.copytree(os.environ['RUST_TREE'],tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    (tree/'target').mkdir(exist_ok=True)
    # Check the stock build inputs before switching workspace roots.
    for name in ('Cargo.toml','build.rs','src/lib.rs','src/mutation.rs','src/mutation_gates.rs','src/mutation_host.rs'):
        path=tree/'web'/name
        assert path.read_bytes()==(Path(os.environ['RUST_TREE'])/'web'/name).read_bytes()
    env=dict(os.environ,NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    compared={}
    for group,crate in [('dependent','exact-web-routes-check'),('web','exact-static-web')]:
        linked=work/('linked-'+group+'.log')
        stock=work/('stock-'+group+'.log')
        if group=='web' and not (work/'linked-full.json').exists():
            raise RuntimeError('finish the linked suites before comparing failed web targets')
        observed=collect(linked)
        cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p',crate]
        if group=='web':
            for target in observed['failed_targets']: cmd+=['--test',target]
            if re.search(r'error: test failed, to rerun pass .*? --lib',linked.read_text()):cmd+=['--lib']
            if not observed['failed']:continue
        print(' '.join(cmd),flush=True)
        with stock.open('w') as output:
            rc=subprocess.run(offline(cmd),cwd=tree,env=env,stdout=output,stderr=subprocess.STDOUT).returncode
        original=collect(stock)
        data=dict(rust=original,exit=rc,linked=observed,command=' '.join(cmd),
            linked_only=sorted(set(observed['failures'])-set(original['failures'])),
            stock_only=sorted(set(original['failures'])-set(observed['failures'])))
        compared[group]=data
        print(group,original['passed'],original['failed'],data['linked_only'],flush=True)
        (work/'comparison.json').write_text(json.dumps(compared))
    return compared

if __name__=='__main__': contrast(Path(os.environ['TMPDIR']))
