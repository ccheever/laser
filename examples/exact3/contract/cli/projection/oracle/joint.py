"""Link both K modules for the original declaration target, with one copy of base."""
import json,os,platform,re,shutil,subprocess
from pathlib import Path
import linker
from decl import assemble
from join import join
from integration import stage,count

def combine(work):
    work.mkdir(exist_ok=True,parents=True)
    projection=join(work)
    imports,body=projection.split('\n',1)
    body=re.sub('^from .*\n','',body,flags=re.M)
    lex=assemble(work)
    # Keep one indentation style in the assembled source.
    lex=re.sub('^(  )+',lambda m:'\t'*(len(m[0])//2),lex,flags=re.M)
    (work/'projection.lsrk').write_text(imports+'\n'+lex+body)

def run():
    base=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'cli-projection'
    tree=Path(os.environ['RUST_TREE']).resolve()
    work=base/'joint'
    work.mkdir(exist_ok=True,parents=True)
    (work/'limits.lsrk').write_text(join(work)+Path('oracle/limits.lsrk').read_text())
    replay=[os.environ['LASER'],'test','limits.lsrk','--pilot-fuel','2000000000','--json']
    decision=linker.probe(work)
    limits=json.loads(subprocess.check_output(replay,cwd=work,text=True,env=linker.test_env(work,decision)))
    assert limits['ok'] and len(limits['arms'])==3
    linker.tested(limits,'limits.lsrk')
    combine(work)
    cmd=[os.environ['LASER'],'build','projection.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libprojection.a','--json']
    raw=subprocess.run(cmd,cwd=work,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (work/'build.log').write_text(raw.stdout)
    if raw.returncode:raise RuntimeError(raw.stdout[-1800:])
    info=json.loads(raw.stdout)
    assert info['ok'] and info['verification_mode']=='lean4'
    print('joint Lean',info['lean_approved'],info['lean_total'],flush=True)
    root=stage(work,tree)
    syntax=root/'contract/syntax'
    shutil.copytree(base/'decl/work/contract/syntax/src',syntax/'src',dirs_exist_ok=True)
    manifest=(tree/'contract/syntax/Cargo.toml').read_text()
    manifest=manifest.replace('[dependencies]', '[dependencies]\nsyntax_ffi = { package = "projection", path = "../../projection" }')
    (syntax/'Cargo.toml').write_text(manifest)
    lock=root/'Cargo.lock'
    data=lock.read_text()
    start=data.index('dependencies = [',data.index('\nname = "contract-syntax"\n'))+len('dependencies = [')
    lock.write_text(data[:start]+'\n "projection",'+data[start:])
    cases=Path('contract/cli/tests/it/tests_decl.rs')
    assert (tree/cases).read_bytes()==(root/cases).read_bytes()
    test=['cargo','test','--offline','--locked','-p','contract','--test','it','tests_decl::','--','--test-threads=1']
    env=dict(os.environ,CARGO_PROFILE_DEV_DEBUG='0',CARGO_TARGET_DIR=str(work/'target'))
    result=subprocess.run(test,cwd=root,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/'declarations.log').write_text(result.stdout)
    stats=count(result.stdout)
    print(result.stdout[-1100:],flush=True)
    evidence=dict(compiler_pin=os.environ['K_PIN'],host=platform.platform(),
                  exact3_pin=os.environ.get('EXACT3_PIN') or (Path(os.environ['KPORT'])/'exact3-pin').read_text().strip(),
                  rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
                  native_link=decision,limits_command=['$LASER',*replay[1:]],limits=limits,
                  build=['$LASER',*cmd[1:]],lean={k:info[k] for k in ('lean_approved','lean_total')},
                  command=test,exit=result.returncode,results=stats)
    Path('oracle/joint.json').write_text(json.dumps(evidence,indent=2)+'\n')
    assert not result.returncode and stats['passed']==(tree/cases).read_text().count('#[test]')

if __name__=='__main__':run()
