"""Test an early return at each adapter call in isolated scratch bindings."""
import re
import shutil
from group_runner import work, run, rustc, evidence

# The compiler also exports public K helpers. The roster here is derived
# from the actual calls in the matching Rust application, excluding helpers
# only called from K.
def controls():
    tmp=work/'early'
    tmp.mkdir(exist_ok=True)
    for f in work.iterdir():
        if f.is_file() and f.suffix in ('.rs','.in','.txt','.contract'):
            shutil.copyfile(f,tmp/f.name)
    jobs=[
        ('cell_cases',['catalog'],[],['adapter']),
        ('inert_cases',['inert','handler','actions'],
         ['contract_syntax','contract_types','exact_kernel_style','contract_lower'],['adapted']),
        ('preview_cases',['options','previews'],['contract_syntax','serde_json'],['preview_options']),
        ('gallery_cases',['gallery'],[],[]),
        ('view_cases',['inspection'],['contract_syntax','serde_json','exact_kernel_style'],['inspection_adapter']),
        ('generate_cases',['generate'],[],[]),
        ('place_cases',['placement','catalog'],[],['placement_adapter']),
    ]
    for sub in ['abi','bridge']:
        (tmp/sub).mkdir(exist_ok=True)
        for path in (work/sub).glob('*.rs'):
            code=path.read_text()
            def seed(m):
                name=m[1]
                return m[0]+'''
    if std::env::var("GALLERY_SKIP").as_deref()==Ok("'''+name+'''") {
        eprintln!("skipped '''+name+'''");
        return Ok(Default::default());
    }'''
            code=re.sub(r'pub fn (cli_[a-z0-9_]+)\([^\n]+\) -> Result<[^\n]+> \{',seed,code)
            (tmp/sub/path.name).write_text(code)
    total=0
    for src,libs,deps,adapters in jobs:
        body='\n'.join((tmp/(m+'.rs')).read_text() for m in [src,*adapters])
        names=sorted(set(re.findall(r'::(cli_\w+)\(',body)))
        assert names,src
        binary=src+'_early'
        rustc('early/'+src,binary,'-Lnative=.',*['-lstatic='+m for m in libs],deps=deps)
        run(2,'control_'+src,['./'+binary])
        for name in names:
            text=run(2,'skip_'+name,['./'+binary],exits=(-6,101),GALLERY_SKIP=name)
            assert 'skipped '+name in text and 'panicked at' in text
            evidence['rungs']['2'][-1].update(refused=True)
            total+=1
    evidence['early_returns_refused']=total
