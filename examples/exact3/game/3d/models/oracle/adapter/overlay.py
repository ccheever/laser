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
    s=s.replace('catalogue: s.catalogue.clone(),','catalogue: s.catalogue.clone(), plan: s.plan.clone(),')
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
