from work import *

def bindings():
    lib=OUT/'libobserve_k.rlib'
    run('rustc','--edition=2024','--crate-type=rlib','--crate-name=observe_k','-Copt-level=3',
        'observe.rs',f'-Lnative={OUT}','-lstatic=observe','-o',lib)
    return f'-Ldependency={OUT} --extern=observe_k={lib}'

def integrated():
    work=workspace('integrated')
    src=work/'layout/api/src/incremental'
    u=src/'unfinished.rs'
    u.write_text(u.read_text().split('impl<T:')[0]+Path('oracle/adapter/guards.rs').read_text().replace('FLAGS',Path('oracle/flags.rs').read_text()))
    with (src.parent/'incremental.rs').open('a') as f:
        f.write('\npub(crate) use unfinished::obs_allowed;\n')
    with (src.parent/'incremental.rs').open('a') as f:f.write('\nmod obs_wire;\n')
    (src/'obs_wire.rs').write_text('\n'.join(Path('oracle/adapter/'+p+'.rs').read_text() for p in ('row','observe','summary')))
    f=src/'observe.rs'
    s=f.read_text()
    for i,fn in enumerate(['clone_retaining','end_run','clear_questions','release_all','retain','release']):
        body=('' if i==0 or i>=4 else '*self=')+'super::obs_wire::'+('life' if i<4 else 'edge')+f'(self,arena,{i})'
        s=replace_fn(s,fn,lambda b:body)
    s=replace_fn(s,'record_observation_inner',lambda b:'super::obs_wire::record(self,caller,node,solver,kind,answer,node_run,force_ineligible)')
    s=replace_fn(s,'parent_summary_eq',lambda b:'use super::obs_wire::*; observe_k::la_parent_summary_eq(&summary_style(style),&summary(a),&summary(b)).unwrap()')
    f.write_text(s)
    f=src/'children.rs'
    original=f.read_text()
    def part(a,b): return original[original.index(a):original.index(b,original.index(a)+1)]
    f.write_text(original[:original.index("/// A job's bookmarks")].replace('pub overlays:', 'ordered:Vec<u32>,pub overlays:')+
        Path('oracle/adapter/marks.rs').read_text()+part('pub struct ChildResume', 'impl CompletedChildren')+
        part('pub struct ChildAnswers','impl StepContext')+part('pub struct SavedChildren','impl SavedChildren')+
        Path('oracle/adapter/children.rs').read_text())
    flags=bindings()
    env={'RUSTFLAGS':flags,'RUSTDOCFLAGS':flags}
    return [suite(work,name,env) for name in ['exact-layout','exact-layout-grid']]
