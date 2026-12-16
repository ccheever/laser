import ast,contextlib,json,shutil
from pathlib import Path
here=Path(__file__).parent

@contextlib.contextmanager
def reference(dest):
    style=dest/'kernel/style'
    assert 'libm = "=0.2.16"' in (style/'Cargo.toml').read_text().split('[dev-dependencies]')[0]
    p=style/'src/style/border.rs'
    ex=style/'examples/effects.rs'
    public=style/'src/style.rs'
    old={f:f.read_text() for f in (p,ex,public)}
    assert old[p].count('.powf(')==old[p].count('.floor(')==1
    try:
        p.write_text(old[p].replace('.powf(','.ks_powf(').replace('.floor(','.ks_floor(')+'\n'+(here/'math.rs').read_text())
        public.write_text(old[public]+'\n#[doc(hidden)]pub use border::ks_fx_math;\n')
        ex.write_text(old[ex][:old[ex].rfind('}')]+
            'println!("platform {:?}",exact_kernel_style::style::ks_fx_math());\n}\n')
        yield
    finally:
        for file,text in old.items():file.write_text(text)

def metrics(raw):
    rows=ast.literal_eval(raw.strip())
    assert len(rows)==2 and all(a>0 for a,_,_ in rows)
    return {k:dict(inputs=a,different=b,max_ulp=c) for k,(a,b,c) in zip(['powf','floorf'],rows)}

def generated(cargo,ex,stage,env):
    p=ex/'effects_generated.rs'
    shutil.copy(here/'grammar.rs',p)
    shutil.copy(here/'bridge.inc',ex/'effects_bridge.inc')
    try:
        out=cargo('stock','run','-p','exact-kernel-style','--example',p.stem,env=env)
    finally:
        p.unlink(missing_ok=True)
    result,triples,stats=out.splitlines()
    n,raw=result.split(' ',1)
    counts=json.loads(raw)
    names='velocity rotate axis translate translate_z perspective stretch backdrop box glyph stroke palette f32_row filter_picker clip_picker'.split()
    assert int(n)>=1000000 and len(counts)==len(names) and all(0<x<int(n) for x in counts)
    stage['effects_generated']=dict(per_entry=int(n),seed='495158',accepted=dict(zip(names,counts)),platform=metrics(stats),border_samples=int(n),threshold_triples=int(triples))
    print('effects',n,counts,flush=True)
