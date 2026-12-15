"""Keep the Rust test files and the oracle crate byte-identical."""
import os, re, subprocess, hashlib, json, shutil
from pathlib import Path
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
                failures=failures,output=output,log=path.name,sha256=hashlib.sha256(path.read_bytes()).hexdigest())

def diff(record):
    a,b=(set(record[g]['failures']) for g in ('stock','adapter'))
    record['only_stock']=sorted(a-b)
    record['only_adapter']=sorted(b-a)
    record['common_failures']=len(a&b)
