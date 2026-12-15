from providers import native
import os,sys,platform,hashlib,subprocess,re,shutil,json,resource,csv,tempfile
from pathlib import Path as P
from cases import replay,gesture_inputs

laser=os.environ['LASER']
work=P(os.environ['TMPDIR']).resolve()
tree=P(os.environ.get('RUST_TREE','.')).resolve()
abi=work/'abi'
src=work/'input.lsrk'
flags='--cfg exact_native --cfg exact_typography --cfg exact_tier2_text --cfg exact_host_appkit'
report=dict(host=platform.platform(),exact3=os.environ['EXACT3_PIN'],compiler=os.environ['K_PIN'],rungs={},passed=False)
stage={}
def run(*cmd,cwd=None,negative=False,env=None):
    command=' '.join(map(str,cmd)).replace(str(work)+'/','').replace(laser,'laser').replace(str(tree),'$RUST_TREE')
    if cmd[0]=='rustc' and '-L' in cmd: command=command.split(' -L')[0]+' -L abi -lstatic=input [Cargo artifact paths]'
    print(command,flush=True)
    stage.setdefault('commands',[]).append(command)
    p=subprocess.run(cmd,cwd=cwd,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    if negative:
        if p.returncode and 'FAIL test_ce_' in p.stdout: return p.stdout
    elif p.returncode==0: return p.stdout
    raise RuntimeError(f'{command} exit {p.returncode}\n{p.stdout[-2800:]}')

def build():
    latest=max(p for p in P('../../../base/snapshot').iterdir() if p.name.isdigit())
    for file in sorted(P('vendor/base/006').rglob('*.lsrk')):
        assert file.read_bytes()==(latest/file.relative_to('vendor/base/006')).read_bytes()
        print(file,'matches',latest)
    stage['base']=latest.name
    stage['laser']=run(laser,'--version').strip()
    assert report['compiler'] in stage['laser']
    abi.mkdir(exist_ok=True)
    src.write_text(production()+native())
    report['source_sha256']=hashlib.sha256(src.read_bytes()).hexdigest()
    for arch in ['native64','wasm32']:
        args=['-o',work/'input.wasm'] if arch=='wasm32' else ['--emit-abi',abi,'--static-lib',abi/'libinput.a']
        log=run(laser,'build',src,'--lean','--target='+arch,'--release',*args)
        data=json.loads(run(laser,"verify",src,"--lean","--target="+arch,"--json"))
        assert data["ok"] and data["lean_certify_ok"]
        approved,total=data["lean_approved_sites"],data["lean_total_sites"]
        residual=total-approved
        assert approved+residual==total
        stage[arch]=dict(approved=approved,residual=residual)

def production():
    return P(os.environ.get("CE_HOME",".."),"types.lsrk").read_text()+"\n"+re.sub("^from .* import .*$", "", "\n".join(P(p).read_text() for p in P("join.list").read_text().splitlines()),flags=re.M)+"\n"

def oracle(cargo):
    libs={}
    for line in cargo.splitlines():
        if line.startswith('{'):
            event=json.loads(line)
            for path in event.get('filenames',[]):
                if path.endswith(('.rlib','.so','.dylib')): libs[event['target']['name']]=P(path)
    body=(tree/'engine/core-engine/src/gesture_commit.rs').read_text()
    (work/'parser.rs').write_text(body[body.index('pub(super) fn parse_core_gesture_commit'):body.index('#[cfg(test)]')])
    (work/'cases.tsv').write_text(gesture_inputs(tree))
    shutil.copy('oracle/gesture.rs',work)
    args=[]
    for parent in sorted(set(p.parent for p in libs.values())):
        args+=['-L','dependency='+str(parent)]
    for name in ['exact_core_engine','exact_plan','exact_scene']:
        args+=['--extern',name+'='+str(libs[name])]
    run('rustc','--edition=2021','-O','--cfg','exact_host_appkit','gesture.rs','-L','abi','-lstatic=input',*args,cwd=work)
    return work/'gesture'

def replay_source():
    return production()+native()+replay(P('oracle/gesture.tsv').read_text())+P('oracle/private.lsrk').read_text()

def test():
    probe=work/'test.lsrk'
    code=replay_source()
    probe.write_text(code)
    log=run(laser,'test',probe)
    n,total=map(int,re.search(r'(\d+)/(\d+) passed',log).groups())
    assert n==total and n
    stage.update(tests=n,arms=['native -O3','forced checks ASan/UBSan','Pilot'])
    wasm=work/'test.wasm'
    run(laser,'build',probe,'--lean','--target=wasm32','--release','-o',wasm)
    stage['wasm']=int(run('node','../oracle/wasm_test.js',wasm))
    assert n==stage['wasm']
    stage['refused']=[]
    for line in P('oracle/mutations.tsv').read_text().splitlines():
        old,new=line.split('\t')
        assert code.count(old)==1,old
        mutant=work/'mutant.lsrk'
        mutant.write_text(code.replace(old,new))
        run(laser,'test',mutant,negative=True)
        stage['refused'].append(line)

def main():
    global stage
    if 'mutate' in sys.argv:
        with tempfile.TemporaryDirectory(dir=work) as tmp:
            path=P(tmp)/'mutation.lsrk'
            path.write_text(replay_source())
            run(laser,'test',path)
        return
    stage=report['rungs'][1]={}
    build()
    stage=report['rungs'][2]={}
    if 'k' not in sys.argv:
        assert 'RUST_TREE' in os.environ
        report['rustc']=run('rustc','--version').strip()
        for row in csv.DictReader(open('coverage.csv')):
            assert (tree/row['rust_path']).read_bytes().count(b'\n')==int(row['rust_lines'])
        stage['RUSTFLAGS']=flags
        cargo=run('cargo','build','--offline','--locked','--target-dir',work/'reference','-p','exact-core-engine','--message-format=json',cwd=tree,env=dict(os.environ,RUSTFLAGS=flags))
        exe=oracle(cargo)
        if 'bench' in sys.argv:
            script='import subprocess,resource,sys;subprocess.run(["./gesture","bench"],check=True);print("combined peak RSS",resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss,"bytes" if sys.platform=="darwin" else "KiB")'
            print('calls rust_ns k_ns checksum')
            print(run(sys.executable,'-c',script,cwd=work))
            return
        vectors=run(exe)
        path=P('oracle/gesture.tsv')
        if 'record' in sys.argv: path.write_text(vectors)
        assert vectors==path.read_text()
        stage['vectors']=len(vectors.splitlines())
        count,valid,invalid=map(int,run(exe,'campaign').split())
        assert count>=1000000 and valid and invalid
        stage['gesture']=dict(compared=count,accepted=valid,invalid_utf8=invalid)
    test()
    report.update(passed=True,verified_rung=2)

if __name__=='__main__':
    try: main()
    except Exception as e:
        stage['failure']=str(e)
        raise
    finally:
        if not set(sys.argv)&{'bench','k','mutate'}:
            P('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
