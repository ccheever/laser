import ast,contextlib,json,shutil
from pathlib import Path
here=Path(__file__).parent

@contextlib.contextmanager
def reference(dest):
    style=dest/'kernel/style'
    assert 'libm = "=0.2.16"' in (style/'Cargo.toml').read_text().split('[dev-dependencies]')[0]
    p=style/'src/control.rs'
    ex=style/'examples/properties_text.rs'
    old={f:f.read_text() for f in (p,ex)}
    assert old[p].count('.round(')==old[p].count('.floor(')==1
    try:
        p.write_text(old[p].replace('.round(','.ks_round(').replace('.floor(','.ks_floor(')+'\n'+(here/'math.rs').read_text())
        ex.write_text(old[ex][:old[ex].rfind('}')]+
            'println!("platform {:?}",exact_kernel_style::control::ks_pt_math());\n}\n')
        yield
    finally:
        for file,text in old.items():file.write_text(text)

def metrics(raw):
    rows=ast.literal_eval(raw.strip())
    assert len(rows)==2 and all(a>0 for a,_,_ in rows)
    return {k:dict(inputs=a,different=b,max_ulp=c) for k,(a,b,c) in zip(['round','floor'],rows)}

def generated(cargo,ex,stage,env):
    p=ex/'properties_generated.rs'
    shutil.copy(here/'grammar.rs',p)
    shutil.copy(here/'bridge.inc',ex/'properties_bridge.inc')
    try:
        out=cargo('stock','run','-p','exact-kernel-style','--example',p.stem,env=env)
    finally:
        p.unlink(missing_ok=True)
    result,stats=out.splitlines()
    n,raw=result.split(' ',1)
    counts=json.loads(raw)
    names='decoration snap alignment touch features variations range shown progress maxlength label edit measure control'.split()
    assert int(n)>=1000000 and len(counts)==len(names) and all(0<x<int(n) for x in counts)
    stage['properties_text_generated']=dict(per_entry=int(n),seed='240157',accepted=dict(zip(names,counts)),platform=metrics(stats))
    print('properties_text',n,counts,flush=True)
