from pathlib import Path
import re,contextlib
here=Path(__file__).parent

@contextlib.contextmanager
def reference(dest):
    saved={}
    def write(p,s):
        saved[p]=p.read_text()
        p.write_text(s)
    try:
        for crate,module in [('svg-parse','path'),('kernel/style','corner')]:
            file=dest/crate/"src"/(module+'.rs')
            src=file.read_text()
            if module=='path':
                start=src.index('fn arc(')
                end=src.index('\n}',start)+2
            else:
                start=src.index('fn corner_points(')
                end=src.index('pub fn apple_radius_limit')
            prefix=src[:start]
            body=re.sub(r'\.(sin_cos|acos|sqrt|tan|ceil|hypot|powf)\(',r'.ks_\1(',src[start:end])
            write(file,prefix+body+src[end:]+'\n'+(here/'maths.rs').read_text())
            manifest=dest/crate/'Cargo.toml'
            write(manifest,manifest.read_text().replace('[dependencies]','[dependencies]\nlibm = "=0.2.16"'))
        p=dest/'Cargo.lock'
        pos=p.read_text().index('name = "exact-svg-parse"')
        write(p,p.read_text()[:pos]+p.read_text()[pos:].replace(' "serde_json",',' "libm",\n "serde_json",',1))
        ex=dest/'kernel/style/examples/shapes.rs'
        s=ex.read_text()
        write(ex,s[:s.rfind("}")]+
              'println!("platform {:?}|{:?}",exact_kernel_style::corner::ks_stats(),exact_svg_parse::path::ks_stats());\n}\n')
        yield
    finally:
        for p,s in saved.items():p.write_text(s)

def metrics(raw):
    import ast
    names="powf ceilf sin cos hypot tan acos sqrt ceil".split()
    rows=ast.literal_eval(raw.strip())
    assert len(rows)==len(names)
    return {name:dict(inputs=n,different=d,max_ulp=ulp) for name,(n,d,ulp) in zip(names,rows) if n}

def generated(cargo,ex,stage,env):
    name='shapes_generated'
    p=ex/(name+'.rs')
    p.write_text((here/'grammar.rs').read_text())
    try:
        output=cargo('stock','run','-p','exact-kernel-style','--example',name,env=env)
    finally:
        p.unlink(missing_ok=True)
    data,math=output.splitlines()
    n,corner,shape,clip=map(int,data.split())
    accepted=dict(corner=corner,shape=shape,clip=clip)
    assert n>=1000000 and all(0<x<n for x in accepted.values())
    stage['shapes_generated']=dict(per_entry=n,seed='d2026121515',accepted=accepted,platform=metrics(math))
    print('shapes',n,accepted,flush=True)
