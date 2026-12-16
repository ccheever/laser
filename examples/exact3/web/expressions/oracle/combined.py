"""Check the public web join with the group's landed predecessors."""
from pathlib import Path
import json,os,subprocess,sys

groups=['sanitize','facts','edits','lower','active','expressions']

def assemble(dest):
    # Resolve the web lead's owners and assembly helpers from the web root.
    script="""import sys
from pathlib import Path
sys.path.insert(0,'oracle')
import join
sources=join.sources
def selected(group):
    if group=="active":
        return [Path("active",p+".lsrk") for p in ["vendor/plan/types","vendor/plan/entry","vendor/plan/reader","vendor/plan/code/layout","vendor/plan/code/decode","auth","walk"]]
    return sources(group)
# walk uses one private helper from active/auth. Avoid importing the
# account runtime and its unrelated event/command dependencies.
declarations=join.declarations
def closure(content,path,imports):
    blocks=declarations(content,path,imports)
    if path==Path("active/auth.lsrk"):
        blocks=[b for b in blocks if b[0]=="web_active_index"]
        assert len(blocks)==1
    return blocks
join.declarations=closure
join.sources=selected
join.assemble(sys.argv[2:], Path(sys.argv[1]), {})
"""
    subprocess.run(['python3','-B','-c',script,dest,*groups],cwd='..',check=True)

def combined(work,stage):
    dest=work/'webjoin'
    dest.mkdir(exist_ok=True)
    for staged in dest.glob('*.lsrk'): staged.unlink()
    stage['groups']=groups
    stage['active_sources']=['vendor/plan/types','vendor/plan/entry','vendor/plan/reader','vendor/plan/code/layout','vendor/plan/code/decode','auth::web_active_index','walk']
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
