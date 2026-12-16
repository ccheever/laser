"""Generate native declarations from the same functions used in the K tests."""
import os,runpy,subprocess as sp,sys
from pathlib import Path
home=Path(__file__).resolve().parents[2]
core=Path(os.environ.get('FRAMES_CORE',home.parent))
internal=runpy.run_path(str(core/'oracle/shared.py'))['internal']

def source(name):
    if name=='pages':
        graph=internal(core/'shared/scopetable.lsrk')
    else:
        text=(home/'readers.lsrk').read_text()
        part=text[text.index('// A caller can keep'):text.index('// The Disjoint fixture')]
        walk=text[text.index('pub record GcFramesWalk'):text.index('pub fn gc_frames_subscribe')]
        due=runpy.run_path(str(core/'oracle/base/wake_provider.py'))['source'](core)
        graph='\n'.join([due,*(internal(core/'shared'/(n+'.lsrk')) for n in ('banks','depusers','wake')),walk,part])
    return graph.replace('pub fn ','fn ').replace('pub record ','record ')+'\n'+(home/('live_'+name+'.lsrk')).read_text()

def build(name):
    path=Path('live_'+name+'.lsrk')
    path.write_text(source(name))
    sp.run([os.environ['LASER'],'build',path,'--owner','GcFrame'+name.title(),'--release','--lean',
            '--emit-abi',name,'--static-lib','lib'+name+'.a'],check=True)

methods={'pages':['change','locate','pages','reserve','compact','retained'],
         'users':['load','select']}

def audit():
    env=dict(os.environ)
    env.pop('FRAME_CALLS',None)
    skipped=[]
    changed=[]
    for group,names in methods.items():
        path=Path(group+'_observed.rs')
        env[group.upper()+'_ABI']=str(path.resolve())
        src=Path(group,'live_'+group+'.rs').read_text()
        for name in ['new','create']+names:
            key=group+'_'+name
            skipped.append(key)
            pos=src.index('pub fn '+('r#' if name in names else '')+name+'(')
            pos=src.index('{',pos)+1
            src=src[:pos]+'''
        if std::env::var("SKIP_DIRECTORY").as_deref()==Ok("KEY") {return Err(Error::Trap);}
        static SEEN: std::sync::Once = std::sync::Once::new();
        SEEN.call_once(|| if let Some(dir)=std::env::var_os("FRAME_CALLS") {
            std::fs::write(std::path::Path::new(&dir).join("KEY"), b"called").unwrap();
        });'''.replace('KEY',key)+src[pos:]
            if name in names:
                changed.append(key)
                end=src.index('\n    }',pos)
                pos=src.rindex('\n',pos,end)+1
                value='false' if name in ('load','pages','reserve') else ('1' if name=='compact' else '0')
                src=src[:pos]+f'        if std::env::var("BAD_DIRECTORY").as_deref()==Ok("{key}") {{return Ok({value});}}\n'+src[pos:]
        path.write_text(src)
    sp.run(['rustc','--edition=2021','-Lnative=.','-lstatic=pages','-lstatic=users',Path(__file__).with_name('directory_probe.rs')],env=env,check=True)
    sp.run(['./directory_probe'],env=env,check=True)
    for var,keys in [('BAD_DIRECTORY',changed),('SKIP_DIRECTORY',skipped)]:
        for key in keys:
            p=sp.run(['./directory_probe'],env={**env,var:key},capture_output=True,text=True)
            assert p.returncode and ('Trap' if var=='SKIP_DIRECTORY' else 'assertion') in p.stderr,(key,p.stderr)
    print(len(skipped),'directory omissions and',len(changed),'substitutions refused')

if __name__=='__main__':
    for name in methods: build(name)
    if sys.argv[1:]==['audit']: audit()
