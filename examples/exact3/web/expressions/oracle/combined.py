"""Check the public web join with the group's landed predecessors."""
from pathlib import Path
import json,os,subprocess,sys

groups=['sanitize','facts','edits','lower','expressions']

def assemble(dest):
    # Resolve the web lead's owners and assembly helpers from the web root.
    script="""import sys
from pathlib import Path
sys.path.insert(0,'oracle')
from join import assemble
assemble(sys.argv[2:], Path(sys.argv[1]), {})
"""
    subprocess.run(['python3','-B','-c',script,dest,*groups],cwd='..',check=True)

def combined(work,stage):
    dest=work/'webjoin'
    dest.mkdir(exist_ok=True)
    stage['groups']=groups
    assemble(dest)
    src=dest/'webjoined.lsrk'
    for target in ['native64','wasm32']:
        result=subprocess.run([os.environ['LASER'],'verify',src,'--lean','--target='+target,'--json'],
                              stdout=subprocess.PIPE,text=True)
        (dest/(target+'.json')).write_text(result.stdout)
        j=json.loads(result.stdout)
        if not (j['ok'] and j['lean_certify_ok']):
            raise RuntimeError(str(j.get('entry_diagnostics',[]))[:700]+str(j.get('certification_errors',[]))[:400])
        stage[target]=dict(approved=j['lean_approved_sites'],residual=j['lean_total_sites']-j['lean_approved_sites'])
        print(target,stage[target],flush=True)
    for target,opts in [('native64',['--emit-abi',dest,'--static-lib',dest/'libwebjoined.a']),
                        ('wasm32',['--target=wasm32','-o',dest/'webjoined.wasm'])]:
        output=subprocess.run([os.environ['LASER'],'build',src,'--release','--lean',*opts],
                              capture_output=True,text=True)
        if output.returncode:
            raise RuntimeError((output.stdout+output.stderr)[-1600:])
        stage[target]['release_build']=True
    stage['wasm_replay']=json.loads(subprocess.check_output(
        ['node','oracle/wasm.mjs',dest/'webjoined.wasm'],text=True))
    print('joined replay',stage['wasm_replay'],flush=True)
    from paint import replay
    replay(dest,stage)
    (work/'combined.json').write_text(json.dumps(stage,indent=2)+'\n')
