"""Run the actual workspace suites in a private mirror, preserving both failures and passes."""
import json,os,sys,shutil,subprocess,re,shlex
from pathlib import Path
from adapter.install import install,adapter

command=['cargo','test','--offline','--locked','--no-fail-fast','-p','contract','-p','exact-agent-mcp','--','--test-threads=2']

def setup(base,rust):
    tree=base/'tree'
    if tree.exists():
        if not (tree/'.vocab-scratch').is_file():raise RuntimeError('unmarked existing tree')
        if (tree/'target').exists():(tree/'target').rename(base/'previous-target')
        shutil.rmtree(tree)
    shutil.copytree(rust,tree,symlinks=True,ignore=lambda p,files:['.git','target'] if Path(p)==rust else [])
    subprocess.run(['git','init','-q'],cwd=tree,check=True)
    subprocess.run(['git','add','-f','--','.',':!target'],cwd=tree,check=True)
    (tree/'.vocab-scratch').touch()
    if (base/'previous-target').exists():(base/'previous-target').rename(tree/'target')
    for name in ['functions.rs','vocab.rs','vocab/card.rs','vocab/concepts.rs']:
        (tree/'contract/cli/src'/name).touch()

def run(base,work,rust,phase):
    tree=base/'tree'
    assert (tree/'.vocab-scratch').is_file()
    temp=base/'fixtures'
    temp.mkdir(exist_ok=True)
    env=dict(os.environ,TMPDIR=str(temp),CARGO_PROFILE_TEST_DEBUG='0',CARGO_TARGET_DIR=str(tree/'target'))
    env.pop('EXACT_ROOT',None)
    if phase=='adapter':
        install(tree,rust,work)
        env.update(VOCAB_WORK=str(work),RUSTC_WRAPPER=str(adapter/'compiler.py'),RUSTDOCFLAGS='-L dependency='+str(work)+' --extern vocab_k='+str(work/'libvocab_k.rlib'))
    path=base/(phase+'-full.log')
    with path.open('w') as log:
        status=subprocess.run(command,cwd=tree,env=env,stdout=log,stderr=subprocess.STDOUT).returncode
    (base/(phase+'.exit')).write_text(str(status))
    supplement(base,tree,phase,env)

def supplement(base,tree,phase,env):
    log=(base/(phase+'-full.log')).read_text(errors='replace')
    match=re.search(r'Running tests/it/main.rs \((.+?)\)',log)
    if not match:raise RuntimeError(log[-1800:])
    binary=tree/match[1]
    cli=tree/'contract/cli'
    def invoke(args,tag):
        row=subprocess.run([binary,*args],cwd=cli,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (base/(phase+'-'+tag+'.log')).write_bytes(row.stdout)
        return row.stdout.decode(errors='replace')
    names=set(re.findall(r'^(.*): test$',invoke(['--list'],'list'),re.M))
    # Capture every actual argv without changing any test assertion.
    capture=base/(phase+'-args')
    if capture.exists():shutil.rmtree(capture)
    capture.mkdir()
    env['VOCAB_INPUTS']=str(capture)
    shim=base/'capture'
    subprocess.run(['rustc','--edition=2021',adapter.parent/'capture.rs','-o',shim],env=env,check=True)
    target=tree/'target/debug/contract'
    real=target.with_name('contract-stock')
    target.rename(real)
    try:
        shutil.copyfile(shim,target)
        target.chmod(0o755)
        selected=invoke(['vocab::','docs::','--test-threads=2'],'selected')
    finally:real.replace(target)
    args=sorted(p.read_bytes().decode().split('\0')[:-1] for p in capture.iterdir())
    (base/(phase+'-inputs.json')).write_text(json.dumps(args))
    if args!=json.loads((adapter.parent/'captured.json').read_text()):
        print('Capture changed, inspect both multisets',flush=True)
    # A stack overflow aborts a test binary. Keep the failure, then run
    # the remaining cases. Bisect aborts down to individual names.
    section=log[match.end():].split('     Running ',1)[0]
    rest=sorted(names-set(results(section))-set(results(selected)))
    def retry(batch,tag):
        if not batch:return
        text=invoke(['--test-threads=2','--exact',*batch],tag)
        missing=sorted(set(batch)-set(results(text)))
        if missing and len(batch)>1:
            at=(len(missing)+1)//2
            retry(missing[:at],tag+'a')
            retry(missing[at:],tag+'b')
    retry(rest,'tail')

def results(text):
    return dict(re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)',text,re.M))

if __name__=='__main__':
    base=Path(sys.argv[1]).resolve()
    work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'vocabulary'
    rust=Path(os.environ['RUST_TREE']).resolve()
    if sys.argv[2]=='setup':setup(base,rust)
    else:run(base,work,rust,sys.argv[2])
