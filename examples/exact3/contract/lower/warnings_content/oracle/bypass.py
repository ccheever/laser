"""Reject default returns at the generated boundary for each visitor."""
import re,shutil

def verify(run,work,oracle,rows):
    d=work/'skip'
    d.mkdir(exist_ok=True)
    (d/'abi').mkdir(exist_ok=True)
    def instrument(m):
        select='"'+m[1]+'"'
        if m[1]=='content':select='format!("op{}",op)'
        return m[0]+'''
    if std::env::var("WC_SKIP").ok().as_deref()==Some(&'''+select+'''){
        eprintln!("skipped {}",'''+select+''');
        return Ok(Default::default());
    }
'''
    raw=(work/'abi/content.rs').read_text()
    code=re.sub(r'^pub fn cl_warnings_(\w+)\(.*?\{',instrument,raw,flags=re.M)
    (d/'abi/content.rs').write_text(code)
    shutil.copyfile(oracle/'native.rs',d/'native.rs')
    shutil.copyfile(work/'aria',d/'aria')
    run(['rustc','--edition=2021','-Awarnings','-O','native.rs','-L..','-lstatic=content'],d)
    probes=[]
    for op in range(1,23):
        names={2:['op2','span_keys'],12:['split_light_dark'],13:['same_light_dark'],14:['dark_accent_fill'],
               15:['applied'],20:['names_may_match'],21:['op21','count_plan'],22:['style_find','style_lookup','style_insert','style_store','style_value']}.get(op,[f'op{op}'])
        data=next(r for r in rows if r.startswith(str(op)+'\t') and r.split('\t')[2] not in ('','00'))
        for name in names:
            (d/'request.tsv').write_text(data+'\n')
            run(['./native'],d,stdin=data+'\n')
            log=run(['env','WC_SKIP='+name,'./native'],d,True,stdin=data+'\n')
            assert 'skipped '+name in log and ('panicked' in log or 'mismatch' in log),name
            probes.append(name)
    return probes
