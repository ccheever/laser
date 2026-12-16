"""Generate one native owner with the published, unmodified declaration operations."""
from pathlib import Path
import os,runpy,subprocess as sp

home=Path(__file__).resolve().parents[2]
core=Path(os.environ.get('FRAMES_CORE',home.parent))
internal=runpy.run_path(str(core/'oracle/shared.py'))['internal']

def source():
    return '\n'.join(internal(core/'shared'/(n+'.lsrk')) for n in ('payload','instance','owner','runindex'))+'\n'+(home/'live_run.lsrk').read_text()

def build():
    Path('live_run.lsrk').write_text(source())
    sp.run([os.environ['LASER'],'build','live_run.lsrk','--owner','GcFrameRun',
            '--release','--lean','--emit-abi','runs','--static-lib','libruns.a'],check=True)

methods=['new','create','prepare','declare','retire']

def audit():
    src=Path('runs/live_run.rs').read_text()
    for name in methods:
        start=src.index('pub fn '+('' if name in ('new','create') else 'r#')+name+'(')
        pos=src.index('{',start)+1
        src=src[:pos]+'''
        if std::env::var("SKIP_RUN").as_deref()==Ok("METHOD") {return Err(Error::Trap);}
        static SEEN: std::sync::Once = std::sync::Once::new();
        SEEN.call_once(|| if let Some(dir)=std::env::var_os("FRAME_CALLS") {
            std::fs::write(std::path::Path::new(&dir).join("run_METHOD"), b"called").unwrap();
        });'''.replace('METHOD',name)+src[pos:]
        if name in ('prepare','declare','retire'):
            pos=src.index('match pair as u32',pos)
            fault={'prepare':'arg_prefix[1]=999;', 'declare':'arg_result[0]=0;', 'retire':'return Ok(false);'}[name]
            src=src[:pos]+f'if std::env::var("BAD_RUN").as_deref()==Ok("{name}") {{ {fault} }}\n        '+src[pos:]
    Path('run_observed.rs').write_text(src)
    env=dict(os.environ,RUN_ABI=str(Path('run_observed.rs').resolve()))
    env.pop('FRAME_CALLS',None)
    sp.run(['rustc','--edition=2021','-Lnative=.','-lstatic=runs',Path(__file__).with_name('run_probe.rs')],env=env,check=True)
    sp.run(['./run_probe'],env=env,check=True)
    for var,group in [('SKIP_RUN',methods),('BAD_RUN',methods[2:])]:
        for name in group:
            p=sp.run(['./run_probe'],env={**env,var:name},capture_output=True,text=True)
            assert p.returncode and ('Trap' if var=='SKIP_RUN' else 'assertion') in p.stderr,p.stderr
    print('Five Run omissions and three changed answers refused')

if __name__=='__main__':
    import sys
    build()
    if sys.argv[1:]==['audit']: audit()
