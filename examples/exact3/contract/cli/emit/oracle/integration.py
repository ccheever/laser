"""Keep the Rust test files and the oracle crate byte-identical."""
import os, re, subprocess, hashlib, json, shutil
from pathlib import Path
from collections import Counter
from adapter.install import install, suite
from live import live

def stock(work,rust):
    tree=work/'tree'
    helper=Path('../oracle/adapter/integrate.py').resolve()
    subprocess.run(['python3',helper,'stock'],cwd=work,check=True)
    os.environ['CARGO_TARGET_DIR']=str(tree/'target')
    return tree

def suites(work,rust,tree,record):
    for group in ('stock','adapter'):
        if group=='adapter': install(work,tree,rust)
        for n in ('rust_shapes','typescript','typescript_refusals'):
            path=Path('contract/cli/tests/it')/(n+'.rs')
            assert (tree/path).read_bytes()==(rust/path).read_bytes()
        with (work/(group+'.log')).open('w') as log:
            rc=subprocess.call(suite,cwd=tree,stdout=log,stderr=subprocess.STDOUT)
        row=counts(work/(group+'.log'),rust,rc)
        record[group]=row
        print(group,row['passed'],row['failed'],row['assigned'],row['dependent'])
        if row['missing']:
            targets=['cargo','test','--offline','--locked',*suite[4:suite.index('--no-fail-fast')],'-p','contract','--test','it','--','rust_shapes::','typescript::','typescript_refusals::','--test-threads=2']
            with (work/(group+'-assigned.log')).open('w') as log:
                rc=subprocess.call(targets,cwd=tree,stdout=log,stderr=subprocess.STDOUT)
            record[group+'_focused']=counts(work/(group+'-assigned.log'),rust,rc,targets)
        record[group+'_runtime']=live(work,tree,group)
    diff(record)
    output=''
    for group in ('stock','adapter'):
        for ext in ('.log','-live.log'):
            path=work/(group+ext)
            output+='--- '+path.name+' ---\n'+path.read_text(errors='replace').replace(str(work.parent),'$SCRATCH').replace(str(rust),'$RUST_TREE')+'\n'
    import gzip
    Path('oracle/suite-output.txt.gz').write_bytes(gzip.compress(output.encode(),mtime=0))
    record['output_archive']='oracle/suite-output.txt.gz'

def counts(path,rust,rc,command=suite):
    s=path.read_text(errors='replace')
    tests=re.findall(r'^test (.*?) \.\.\. (ok|FAILED|ignored[^\n]*)$',s,re.M)
    wanted=set()
    for n in ('rust_shapes','typescript','typescript_refusals'):
        source=(rust/f'contract/cli/tests/it/{n}.rs').read_text()
        wanted.update(n+'::'+i for i in re.findall(r'#\[test\]\s*fn (\w+)\(',source))
    parts=re.split('Running unittests src/lib.rs .*?exact[-_]agent[-_]mcp',s,maxsplit=1)
    dependent=parts[1] if len(parts)==2 else ''
    passed=[n for n,x in tests if x=='ok']
    failures=sorted(n for n,x in tests if x=='FAILED')
    inventory=sorted((n, 'ignored' if x.startswith('ignored') else 'ran') for n,x in tests)
    errors=[line for line in s.splitlines() if line.startswith(('error:', 'error[', 'fatal runtime error:'))
            and not re.match(r'^error: (test failed, to rerun pass |[0-9]+ targets? failed:)',line)]
    inventory_hash=hashlib.sha256(json.dumps(inventory).encode()).hexdigest()
    totals=re.findall(r'test result: \S+ (\d+) passed; (\d+) failed; (\d+) ignored',s)
    summary=[sum(int(x) for x in col) for col in zip(*totals)]
    missing=sorted(wanted-set(passed))
    output=[]
    for line in s.splitlines():
        if re.search('panicked at |^error: |^fatal runtime error|signal: |^called |instructions exceed |^assertion .*failed|^Refusal ',line):
            output.append(line[:450].replace(str(path.parent),'$WORK').replace(str(rust),'$RUST_TREE'))
    return dict(command=' '.join(command),exit=rc,passed=len(passed),failed=len(failures),
                ignored=sum(x.startswith('ignored') for _,x in tests),summed_harness_totals=summary,
                assigned=len(wanted)-len(missing),missing=missing,
                dependent=len(re.findall(r'^test .* \.\.\. ok$',dependent,re.M)),
                inventory_sha256=inventory_hash,unexpected_errors=len(errors),
                failures=failures,output=output,log=path.name,sha256=hashlib.sha256(path.read_bytes()).hexdigest())

def diff(record):
    a,b=(Counter(record[g]['failures']) for g in ('stock','adapter'))
    record['only_stock']=sorted((a-b).elements())
    record['only_adapter']=sorted((b-a).elements())
    record['common_failures']=sum((a&b).values())

    record['same_inventory']=record['stock']['inventory_sha256']==record['adapter']['inventory_sha256']

def integration_failures(results):
    # A shared baseline is admissible for the differential check only.
    # Never accept an incomplete run, a compile failure, a changed test
    # inventory, a missing assigned test or a new failure.
    bad=[]
    for name in ('stock','adapter'):
        row=results[name]
        totals=[row[k] for k in ('passed','failed','ignored')]
        if (row['exit']!=(101 if row['failed'] else 0) or row['unexpected_errors']
            or row['summed_harness_totals']!=totals or row['missing'] or not row['dependent']):
            bad.append(name)
    if not results['same_inventory']: bad.append('different suite inventories')
    if results['only_adapter']: bad.append('adapter-only failures')
    for name in ('stock_runtime','adapter_runtime'):
        probe=results[name]
        if (probe['exit'] or not probe['answers'] or probe['generated_per_client']<1000000
                or probe['checked_owner_cases']<1000000):
            bad.append(name)
    if not results['adapter_runtime']['controls_complete']: bad.append('adapter return controls')
    if results['stock_runtime']['answers']!=results['adapter_runtime']['answers']: bad.append('runtime count')
    return bad
