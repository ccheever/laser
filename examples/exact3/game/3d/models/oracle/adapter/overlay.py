"""Install the native model adapter only inside the scratch copy."""
from pathlib import Path
import os,re
here=Path(__file__).resolve().parent

def install(src):
    path=src/'model_look.rs'
    decl=path.read_text().split('impl ModelLook {')[0]
    fields=re.findall(r'(?m)^    (\w+): u\d+,',decl.split('pub(crate) struct ModelFx {')[1].split('}')[0])
    assert len(fields)==14
    for a,b in [('ModelFx','k::G3ModelFx'),('k::G3ModelFx','ModelFx')]:
        decl+=f'impl From<{a}> for {b} {{fn from(v:{a})->Self {{Self{{'
        decl+=','.join(f'{field}:v.{field} as _' for field in fields)+'}}}\n'
    path.write_text(decl+(here/'look.rs').read_text())
    path=src/'models.rs'
    s=path.read_text()
    path.write_text(s[:s.index('fn pool(')]+(here/'assets.rs').read_text()+'\n'+s[s.index('macro_rules! assets'):])
    s=path.read_text()
    s=s.replace('pub(super) struct State {','pub(super) struct State {\n    plan: Vec<u32>,')
    assert s.count('work: [std::cell::Cell<u64>; 2]')==1
    s=s.replace('work: [std::cell::Cell<u64>; 2]', 'work: std::cell::Cell<mk::G3ModelWork>')
    assert s.count('work: Default::default(),')==2
    s=s.replace('work: Default::default(),','work: std::cell::Cell::new(mk::g3_model_work_new().unwrap()),')
    s=s.replace('catalogue: s.catalogue.clone(),','catalogue: s.catalogue.clone(), plan: s.plan.clone(),')
    def splice(before,after,body=''):
        nonlocal s
        i=s.index(before)
        s=s[:i]+body+'\n'+s[s.index(after,i):]
    splice('impl State {','pub type Waiting')
    splice('macro_rules! assets {','pub(crate) struct Attached')
    splice('/// Index into [`HeldModel::drawn`]', 'impl ModelAssets {')
    splice('fn count(a: &Attached<()>','    fn extension(&self) {}',(here/'sync.rs').read_text()+'\nimpl ModelAssets {')
    s=s[:s.index('impl PartBounds for Vec<')]+(here/'bounds.rs').read_text()
    s=s.replace('self.unregistered("models", 0);','let q=mk::g3_solids_models(self.drawn.is_some(),self.models.is_some(),assets.1.motion().is_some()).unwrap(); if q.status==1 { self.unregistered("models",0); }')
    s=s.replace('assert!(self.models.is_none(), "M-pool:', 'assert!(q.status==0, "M-pool:')
    s=s.replace('assert!(models.is_none(), "M-pool:', 'assert!(mk::g3_solids_models(false,models.is_some(),true).unwrap().status==0, "M-pool:')
    s=s.replace('cfg!(debug_assertions) && self.faults & 1 << fault as u64 != 0','mk::g3_model_seeded(self.faults,fault as u32,cfg!(debug_assertions)).unwrap()')
    s=s.replace('&mut m.pixels[(binding - 2) as usize][layer as usize]', '{let q=mk::g3_model_layer(binding,layer).unwrap(); assert_eq!(q.status,0); &mut m.pixels[q.detail as usize][q.completed as usize]}')
    s=s.replace('if let Some(motion) = self.motion.motion() {','if mk::g3_model_motion(true,self.motion.motion().is_some()).unwrap() { let motion=self.motion.motion().unwrap();')
    s=s.replace('assert!(!s.registered, "M-owner:', 'assert!(mk::g3_solids_models(s.registered,false,true).unwrap().status==0, "M-owner:')
    s=s.replace('self.models\n            .as_ref()\n            .is_some_and(|(m, _)| m.motion.animation().borrow().sockets())', 'mk::g3_model_motion(self.models.is_some(),self.models.as_ref().is_some_and(|(m, _)| m.motion.animation().borrow().sockets())).unwrap()')
    s=s.replace('self.panes();\n                let motion', 'assert_eq!(q.completed,6); if q.remaining==1 { self.panes(); }\n                let motion')
    path.write_text(s)
    (src/'model_arrival.rs').write_text((here/'arrival.rs').read_text())
    return ['model_look.rs','models.rs','model_arrival.rs']

def scenes(run,work,game):
    trace=work/'model-entries.tsv'
    os.environ['G3_MODELS_ENTRIES']=str(trace)
    try:
        output=run('cargo','test','--offline','--locked','-p','exact-game-3d','--test','suite',
                   '--','stand_ins::','model_lifecycle::','picture_layers::','model_setup::',
                   'compressed_models::','model_cast_shadows::','--test-threads=2',cwd=game,merged=True)
        other=run('cargo','test','--offline','--locked','-p','exact-game-3d','--test','models',
                  '--','--test-threads=2',cwd=game,merged=True)
    finally:
        del os.environ['G3_MODELS_ENTRIES']
    entries={name:set() for name in re.findall(r'(?m)^test ([\w:]+)(?: - should panic)? \.\.\. ok$',output+other)}
    assert len(entries)==43,entries.keys()
    for line in trace.read_text().splitlines():
        test,entry=line.split('\t')
        entries[test].add(entry)
    assert all(entries[name] for name in entries if name.startswith(('picture_layers::','model_setup::')))
    active=set().union(*entries.values())
    assert {'g3_model_look_of','g3_model_look_stand_in','g3_model_look_factor','g3_model_look_pack','g3_model_look_query'}<=active
    return {t:sorted(entries[t]) for t in sorted(entries)}

def extras(run,work,game):
    """Second pass with additional API clients, after all original tests."""
    import shutil
    root=game/'3d'
    tests=root/'tests'
    original=(tests/'model_lifecycle.rs').read_text()
    cases=original[original.index('fn digest('):original.index('#[test]',original.index('fn records_with('))]
    sampling=(tests/'compressed_models.rs').read_text()
    cases+=sampling[sampling.index('    fn fixtures()'):sampling.index('    fn verify_backend')]
    bundle=(tests/'model_scene/bundle.rs').read_text()
    cases+=bundle.replace('#[cfg(target_arch = "wasm32")]','')
    browser=(root/'examples/models_wasm.rs').read_text()
    cases+='fn browser(frames:&[exact_gpu_device::Frame])->Vec<u8> {\n'
    cases+=browser[browser.index('    let mut bytes'):browser.index('    Box::leak')].replace('scene::frames()', 'frames')+'out\n}\n'
    (root/'g3_cases.rs').write_text(cases)
    shutil.copyfile(here/'extra.rs',root/'g3_models.rs')
    manifest=root/'Cargo.toml'
    with manifest.open('a') as f:
        f.write('\n[[test]]\nname="g3_models"\npath="g3_models.rs"\n')
    records=work/'corpus'
    (records/'records').mkdir(parents=True,exist_ok=True)
    evidence=work/'contact'
    release=work/'census.release'
    release.touch()
    trace=work/'model-extra.tsv'
    trace.write_bytes(b'')
    env=dict(G3_MODELS_ENTRIES=str(trace),EXACT_MODEL_RECORDS=str(records),
             EXACT_MODEL_EVIDENCE=str(evidence),EXACT_MODEL_NAMES='',
             MODEL_CENSUS_COUNT='1000',MODEL_CENSUS_RELEASE=str(release))
    saved={k:os.environ.get(k) for k in env}
    os.environ.update(env)
    def cargo(target,*extra):
        return run('cargo','test','--offline','--locked','-p','exact-game-3d','--test',target,
                   '--',*extra,'--test-threads=1',cwd=game,merged=True)
    try:
        out=cargo('g3_models')
        out+=cargo('suite','--ignored','--exact','model_corpus::every_external_model_draws_in_a_contact_sheet')
        assert (evidence/'contact.png').read_bytes().startswith(b'\x89PNG')
        assert (evidence/'contact.txt').stat().st_size>0
        out+=cargo('models','--ignored','--exact','host_allocation_census')
        out+=cargo('suite','--ignored','--exact','model_measure::rigid_models_sync_and_frame')
    finally:
        for k,v in saved.items():
            if v is None: os.environ.pop(k,None)
            else: os.environ[k]=v
    entries={name:set() for name in re.findall(r'(?m)^test ([\w:]+) \.\.\. ok$',out)}
    assert len(entries)==8,entries.keys()
    for line in trace.read_text().splitlines():
        test,entry=line.split('\t')
        entries[test].add(entry)
    assert all(entries.values())
    return {t:sorted(entries[t]) for t in sorted(entries)}
