"""One private native owner entry, assembled from the lead's providers."""
import os
import runpy
from pathlib import Path
import subprocess as sp
import sys

home=Path(__file__).resolve().parents[2]
core=Path(os.environ.get('FRAMES_CORE',home.parent))
break_ops=runpy.run_path(str(core/'oracle/base/breaks_provider.py'))['source']
internal=runpy.run_path(str(core/'oracle/shared.py'))['internal']


def source():
    return (break_ops(core).replace('pub fn ','fn ')+internal(core/'shared/breaks.lsrk')
            +(home/'pending_owner.lsrk').read_text())


def build():
    Path('notifications.lsrk').write_text(source())
    sp.run([os.environ['LASER'],'build','notifications.lsrk','--owner','GcFrameNotifications',
            '--release','--lean','--emit-abi','notify','--static-lib','libnotices.a'],check=True)




def audit():
    # Probe the same new/create/update binding used in the Core overlay.
    build()
    binding=Path('notify/notifications.rs').read_text()
    for method in ('new','create','update'):
        prefix='' if method!='update' else 'r#'
        pos=binding.index('{',binding.index('pub fn '+prefix+method+'('))+1
        binding=binding[:pos]+'''
        if std::env::var("SKIP_NOTICE").as_deref()==Ok("METHOD") {return Err(Error::Trap);}
        static SEEN: std::sync::Once = std::sync::Once::new();
        SEEN.call_once(|| if let Some(dir)=std::env::var_os("FRAME_CALLS") {
            std::fs::write(std::path::Path::new(&dir).join("notice_METHOD"), b"called").unwrap();
        });'''.replace('METHOD',method)+binding[pos:]
    binding=binding.replace('Ok(pair as u32)','''Ok(if std::env::var_os("WRONG_SLOT").is_some() {1} else {pair as u32})''')
    Path('noticed.rs').write_text(binding)
    env=dict(os.environ,NOTIFICATIONS_ABI=str(Path('noticed.rs').resolve()))
    env.pop('FRAME_CALLS',None)
    Path('notice_probe.rs').write_text('''#[derive(Copy,Clone)]
struct Entity {index:u32,generation:u32}
'''+(home/'oracle/adapter/notices.rs').read_text()+'''
fn main() {
    let mut pending = PendingBreaks::default();
    let mut v = Vec::new();
    for index in [8,7,8] { pending.push(&mut v,Entity{index,generation:index}); }
    assert_eq!(v.len(),2);
    pending.push(&mut v,Entity{index:8,generation:99});
    assert_eq!(v[0].generation,99);
    v.clear();
    for index in [7,8] { pending.push(&mut v,Entity{index,generation:1}); }
    assert_eq!(v[1].index,8);
}''')
    sp.run(['rustc','--edition=2021','-Lnative=.','notice_probe.rs'],env=env,check=True)
    sp.run(['./notice_probe'],env=env,check=True)
    for k in ('new','create','update','substitution'):
        fault={'WRONG_SLOT':'1'} if k=='substitution' else {'SKIP_NOTICE':k}
        p=sp.run(['./notice_probe'],env={**env,**fault},capture_output=True,text=True)
        assert p.returncode and ('assertion' if k=='substitution' else 'Trap') in p.stderr,p.stderr
    print('Three notification omissions and one substituted slot refused')


if __name__=='__main__':
    if sys.argv[1:]==['audit']: audit()
    else: build()
