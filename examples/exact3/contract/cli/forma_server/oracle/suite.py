"""Rebuild the binary in an isolated copy. No edits to tests or the oracle checkout."""
import os, sys, shutil, subprocess, re, json
from pathlib import Path

target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
work=target/'forma_server'
tree=work/'exact3'
rust=Path(os.environ['RUST_TREE']).resolve()
cli=Path('contract/cli')
modules=['forma_cli','forma_serve','forma_serve_base','forma_serve_contract',
         'forma_serve_rows','forma_serve_shadow_columns','forma_serve_slots']

def prepare():
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,
            ignore=lambda p,files:['.git','target'] if Path(p)==rust else [])
        subprocess.run(['git','init','-q'],cwd=tree,check=True)
        subprocess.run(['git','add','-f','.'],cwd=tree,check=True)
        (tree/'.fs-copy').touch()
    assert (tree/'.fs-copy').is_file()
    for name in ['src/forma.rs','src/forma_serve.rs','src/main.rs']:
        if (tree/cli/name).read_bytes()!=(rust/cli/name).read_bytes():
            shutil.copyfile(rust/cli/name,tree/cli/name)
    for name in ['src/fs_ffi.rs','src/fs_history.rs','src/fs_design.rs','src/fs_parser.rs','build.rs']:
        assert not (rust/cli/name).exists()
        (tree/cli/name).unlink(missing_ok=True)
    for name in modules:
        file=cli/f'tests/it/{name}.rs'
        assert (tree/file).read_bytes()==(rust/file).read_bytes()

def suite(label,full):
    cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p','contract']
    cmd+=['-p','exact-agent-mcp'] if full else ['--test','it']
    cmd+=['--','--test-threads=2']
    if not full: cmd += [name+'::' for name in modules]
    log=work/(label+'.log')
    tmp=work/'tmp'
    tmp.mkdir(exist_ok=True)
    env=dict(os.environ,CARGO_TARGET_DIR=str(tree/'target'),CARGO_PROFILE_TEST_DEBUG='0',TMPDIR=str(tmp))
    print(label, *cmd, flush=True)
    with log.open('w') as f:
        p=subprocess.run(cmd,cwd=tree,env=env,stdout=f,stderr=subprocess.STDOUT)
    out=log.read_text(errors='replace')
    cases=re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)',out,re.M)
    record=dict(command=' '.join(cmd),exit=p.returncode,passed=sum(t=='ok' for n,t in cases),
                ignored=sum(t=='ignored' for n,t in cases),failures=[n for n,t in cases if t=='FAILED'],
                assigned={m:[n for n,t in cases if n.startswith(m+'::') and t=='ok'] for m in modules})
    if p.returncode: record['tail']=out[-2000:].replace(str(work),'$WORK')
    (work/(label+'.json')).write_text(json.dumps(record,indent=2))
    print(record['passed'],len(record['failures']),p.returncode,flush=True)
    return record

if __name__=='__main__':
    prepare()
    suite('stock',False)
    suite('stock_full',True)
