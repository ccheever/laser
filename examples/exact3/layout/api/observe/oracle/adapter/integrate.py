from work import *

def bindings():
    lib=OUT/'libobserve_k.rlib'
    run('rustc','--edition=2024','--crate-type=rlib','--crate-name=observe_k','-Copt-level=3',
        'observe.rs',f'-Lnative={OUT}','-lstatic=observe','-o',lib)
    return [f'-Ldependency={OUT}',f'--extern=observe_k={lib}']

def integrated():
    work=workspace('integrated')
    cold=work/'layout/api/src/job/cold.rs'
    signature='Option<&alloc::collections::BTreeSet<usize>>'
    projection='(mark.fragment == prev).then_some(&mark.overlays)'
    text=cold.read_text()
    assert text.count(signature)==text.count(projection)==1
    cold.write_text(text.replace(signature,'Option<&[usize]>').replace(projection,
        '(mark.fragment == prev).then(|| &**mark.overlays)'))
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
    f.write_text(original[:original.index("use crate::pages::Pages;")]+"use crate::*;\n"+
        Path('oracle/adapter/marks.rs').read_text()+part('pub struct ChildResume', 'impl CompletedChildren')+
        part('pub struct ChildAnswers','impl StepContext')+part('pub struct SavedChildren','impl SavedChildren').replace("&'a Bookmark,", "Bookmark<'a>,")+
        Path('oracle/adapter/children.rs').read_text())
    shutil.copyfile('oracle/adapter/compare.rs',src/'state/compare.rs')
    (src/'state.rs').write_text(Path('oracle/adapter/state.rs').read_text()+Path('oracle/adapter/render.rs').read_text()+
        'impl LayoutJob { pub fn state_text(&self)->String {Dump::render(self)} }\n')
    flags=bindings()
    env={'CARGO_ENCODED_RUSTFLAGS':'\x1f'.join(flags),'CARGO_ENCODED_RUSTDOCFLAGS':'\x1f'.join(flags)}
    suites=[suite(work,name,env) for name in ['exact-layout','exact-layout-grid']]
    from collect import effects
    effects(src)
    # Repeat the private fixtures on the K adapter and compare to the same oracle.
    wire=src/'obs_wire.rs'
    wire.write_text(wire.read_text().replace('job.state.pass_serial=ops[1];','crate::fragment::begin_actions(); job.state.pass_serial=ops[1];'))
    with wire.open('a') as f:
        for name in ['log','scenarios','compare_cases']:
            f.write('\n'+Path('oracle/'+name+'.rs').read_text())
    with (src/'children.rs').open('a') as f:f.write('\n'+Path('oracle/children_cases.rs').read_text())
    f=src/'observe.rs'
    s=f.read_text()
    for fn,wrapper in [('record_observation_inner','record'),('parent_summary_eq','summary')]:
        s=replace_fn(s,fn,lambda b:Path('oracle/'+wrapper+'.rs').read_text().replace('BODY',b))
    f.write_text(s)
    with (src/'state.rs').open('a') as f:f.write(Path('oracle/state_cases.rs').read_text())
    file=OUT/'adapted-rows.txt'
    file.write_text('')
    suites.append(suite(work,'exact-layout',dict(env,OBS_ROWS=str(file)),('--lib','vectors')))
    expected=set(Path('oracle/rows.txt').read_text().splitlines())
    actual=set(file.read_text().splitlines())
    assert actual and actual==expected,sorted(actual^expected)[:2]
    suites[-1]['matched_vectors']=len(actual)
    for phase in range(3):
        assert Path(f'{file}-{phase}').read_bytes()==Path(f'oracle/state{phase}.bin').read_bytes(),phase
    return suites
