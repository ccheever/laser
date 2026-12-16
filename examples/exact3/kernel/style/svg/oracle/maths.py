from pathlib import Path
import contextlib,ast,shutil,json
here=Path(__file__).parent

@contextlib.contextmanager
def reference(dest):
    style=dest/'kernel/style'
    assert 'libm = "=0.2.16"' in (style/'Cargo.toml').read_text().split('[dev-dependencies]')[0]
    p=style/'src/svg/length.rs'
    ex=style/'examples/svg.rs'
    original=p.read_text()
    text=ex.read_text()
    assert original.count('.sqrt()')==1
    try:
        p.write_text(original.replace('.sqrt()','.ks_sqrt()')+'\n'+(here/'math.rs').read_text())
        end=text.index('\n}',text.index('fn main() {'))
        ex.write_text(text[:end]+
            '\n    println!("platform {:?}",exact_kernel_style::svg::length::ks_sqrt_stats());'+text[end:])
        yield
    finally:
        p.write_text(original)
        ex.write_text(text)

def metrics(raw):
    n,d,ulp=ast.literal_eval(raw.strip())
    assert n>0
    return dict(sqrtf=dict(inputs=n,different=d,max_ulp=ulp))

def generated(cargo,ex,stage,env):
    p=ex/'svg_generated.rs'
    shutil.copy(here/'grammar.rs',p)
    shutil.copy(here/'bridge.inc',ex/'svg_bridge.inc')
    try:
        out=cargo('stock','run','-p','exact-kernel-style','--example',p.stem,env=env)
    finally:
        p.unlink(missing_ok=True)
    results,stats=out.splitlines()
    n,raw=results.split(' ',1)
    counts=json.loads(raw)
    names='length attribute list origin order dash paint marker filter view_box motion prefix whole points transforms public_filter'.split()
    assert int(n)>=1000000 and len(counts)==len(names) and all(0<x<int(n) for x in counts)
    sqrt,arcs=stats.split("|")
    names_math="powf ceilf sin cos hypot tan acos sqrt ceil".split()
    platform=metrics(sqrt)
    platform.update({name:dict(inputs=n,different=d,max_ulp=u) for name,(n,d,u) in zip(names_math,ast.literal_eval(arcs)) if n})
    stage['svg_generated']=dict(per_entry=int(n),seed='495158',accepted=dict(zip(names,counts)),platform=platform)
    print('svg',n,counts,flush=True)
