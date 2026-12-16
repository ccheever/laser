from pathlib import Path
import re,ast,contextlib
here=Path(__file__).parent

@contextlib.contextmanager
def reference(dest):
    original={}
    style=dest/'kernel/style'
    try:
        # The parent shapes pass has put libm 0.2.16 in the dependencies.
        assert 'libm = "=0.2.16"' in (style/'Cargo.toml').read_text().split('[dev-dependencies]')[0]
        for name in ('gradient','gradient/placed'):
            file=style/('src/'+name+'.rs')
            text=original[file]=file.read_text()
            body=re.sub(r'\.(sin_cos|hypot|ceil|floor|round)\(',r'.ks_\1(',text)
            extra=(here/'math.rs').read_text() if name=='gradient' else 'use super::GradientMath;\n'
            if name=='gradient':
                call=body.index("crate::style::wide::parse_written(&color)")
                end=body.index(".ok_or(",call)
                body=body[:call]+"crate::style::ks_observe(&color,"+body[call:end]+")"+body[end:]
            file.write_text(body+'\n'+extra)
        file=style/'examples/gradients.rs'
        text=original[file]=file.read_text()
        file.write_text(text[:text.rfind('}')]+
                        'println!("platform {:?}",exact_kernel_style::gradient::ks_gradient_stats());\n}\n')
        yield
    finally:
        for p,source in original.items():p.write_text(source)

def metrics(raw):
    names=['sinf','cosf','hypotf','ceilf','floorf','roundf']
    rows=ast.literal_eval(raw.strip())
    assert len(rows)==len(names)
    return {k:dict(inputs=a,different=b,max_ulp=c) for k,(a,b,c) in zip(names,rows)}
from pathlib import Path
import shutil,json
def generated(cargo,ex,stage,env):
    p=ex/"gradients_generated.rs"
    here=Path(__file__).parent
    shutil.copy(here/'grammar.rs',p)
    src=(here/'reference.inc').read_text()
    authored=src[src.index('fn authored('):src.index('fn method_code(')]
    (ex/'gradients_candidate.inc').write_text(authored+(here/'parse.rs').read_text())
    try:
        output=cargo("stock","run","-p","exact-kernel-style","--example",p.stem,env=env)
    finally:
        p.unlink(missing_ok=True)
    count,raw=output.split(' ',1)
    n=int(count)
    counts=json.loads(raw)
    names=['image','mask','split','refused','header','stop','parse','ink']
    assert n>=1000000 and len(counts)==len(names) and all(0<v<n for v in counts)
    stage['gradients_generated']=dict(per_entry=n,seed="203984195",accepted=dict(zip(names,counts)))
    print('gradients',n,counts,flush=True)
