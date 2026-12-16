"""Challenge each observed binding both before and after calling K."""
import re
import shutil
from group_runner import oracle, work, run, rustc, evidence

# The compiler also exports public K helpers. The roster here is derived
# from the actual calls in the matching Rust application, excluding helpers
# only called from K.

# Deliberately change a valid reply without breaking its representation.
# A sensitivity test must reach the differential comparison, not crash.
changes={
    'cli_driver_compile':'if out_ret==0 {out_ret=1;}',
    'cli_driver_unresolved':'if out_ret>0 {dst[0]=88;}',
    'cli_catalog':'if out_ret>1 { dst[0]=0; }',
    'cli_path_keys':'if ids.len()>3 { ids[3]=1; }',
    'cli_inert_role':'out_ret=0;',
    'cli_inert_collect':'if out_ret>0 { starts.fill(0); out_ret=0; }',
    'cli_inert_publish':'if out_ret>0 { dst[0]=88; }',
    'cli_inert_action':'out_ret=u32::MAX;',
    'cli_inert_handler':'out_ret=0;',
    'cli_inert_compared':'out_ret=0;',
    'cli_inert_sinks':'out_ret^=1;',
    'cli_preview_parse':'state[0]^=1;',
    'cli_preview_match':'out_ret=!out_ret;',
    'cli_preview_inspect':'if !state.is_empty() {state[1]^=8;}',
    'cli_preview_round':'out_ret=1.25f64.to_bits();',
    'cli_gallery_unique':'if out_ret>0 {dst[0]=88;}',
    'cli_gallery_literal':'if out_ret>0 {dst[0]=88;}',
    'cli_gallery_line':'out_ret^=1;',
    'cli_gallery_ignored':'out_ret=!out_ret;',
    'cli_gallery_relative':'if out_ret>0 {dst[0]=88;}',
    'cli_gallery_scope':'out_ret^=1;',
    'cli_gallery_overwrite':'out_ret=!out_ret;',
    'cli_generate':'out_ret=5;',
    'cli_gallery_first_error':'out_ret^=1;',
    'cli_gallery_attribution':'out_ret^=1;',
}


def controls():
    tmp=work/'early'
    tmp.mkdir(exist_ok=True)
    for f in work.iterdir():
        if f.is_file() and f.suffix in ('.jsonl','.rs','.in','.txt','.contract'):
            shutil.copyfile(f,tmp/f.name)
    jobs=[
        ('driver_cases',['visual_driver'],['serde_json'],[]),
        ('cell_cases',['catalog'],[],['adapter']),
        ('inert_cases',['inert','handler','actions','bindings'],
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
            def mark(m):
                name=m[1]
                if name not in changes: return m[0]
                return m[0].replace('    Ok(out_ret)',f"""
    if std::env::var("GALLERY_MARK").as_deref()==Ok("{name}") {{
        eprintln!("marked {name}");
        crate::MARKED.store(true,crate::Ordering::Relaxed);
        {changes[name]}
    }}
    Ok(out_ret)""")
            code=re.sub(r'pub fn (cli_\w+)\([^\n]*\) -> Result<[^\n]+> \{.*?\n\}',mark,code,flags=re.S)
            (tmp/sub/path.name).write_text(code)
    total=0
    covered=set()
    # Obtain the live entry list independently of the oracle jobs.
    live=set()
    for p in (oracle/'adapter').glob('*'):
        if p.suffix in ('.py','.jsonl','.rs','.in'):
            live.update(re.findall(r'::(cli_\w+)\(',p.read_text()))
    driver=(oracle.parents[1]/'driver/oracle/adapter/compile.rs').read_text().split('pub(super) fn path(',1)[0]
    live.update(re.findall(r'::(cli_\w+)\(',driver))
    assert live==set(changes),(live-set(changes),set(changes)-live)
    # Keep generated controls small. Full counts run earlier in check.py.
    env={'GALLERY_COUNT':'256'}
    for src,libs,deps,adapters in jobs:
        body='\n'.join((tmp/(m+'.rs')).read_text() for m in [src,*adapters])
        names=sorted(set(re.findall(r'::(cli_\w+)\(',body)))
        assert names,src
        path=tmp/(src+'.rs')
        code=path.read_text()
        for old,new in [
            ('stock::role(name),adapted::role(name)','adapted::role(name),stock::role(name)'),
            ('names,taken','taken,names'),
            ('want.declarations(),got.declarations()','got.declarations(),want.declarations()'),
            ('label,got.action(c,file,key)','got.action(c,file,key),label'),
            ('state(&opts),state(&got)','state(&got),state(&opts)'),
            ('diags,issues','issues,diags'),
            ('buf,want.as_bytes()','buf.as_slice(),want.as_bytes()'),
            ('dst,name.as_bytes()','dst.as_slice(),name.as_bytes()'),
            ('as usize],&ids,','as usize],ids.as_slice(),'),
            ('as usize],&signature,','as usize],signature.as_slice(),'),
        ]:
            code=code.replace(old,new)
        path.write_text((oracle/'challenge.in').read_text()+code)
        binary=src+'_early'
        rustc('early/'+src,binary,'-Lnative=.',*['-lstatic='+m for m in libs],deps=deps)
        run(2,'control_'+src,['./'+binary],**env)
        for name in names:
            text=run(2,'skip_'+name,['./'+binary],exits=(-6,101),GALLERY_SKIP=name,**env)
            assert 'skipped '+name in text and 'panicked at' in text
            evidence['rungs']['2'][-1].update(refused=True)
            covered.add(name)
            marked=run(2,'mark_'+name,['./'+binary],exits=(86,),GALLERY_MARK=name,**env)
            assert 'marked '+name in marked and 'observed the altered K result' in marked
            bypass=run(2,'substitute_'+name,['./'+binary],exits=(-6,101),GALLERY_MARK=name,GALLERY_SUBSTITUTE='1',**env)
            assert 'marked '+name in bypass and 'unresponsive adapter returned the stock answer' in bypass
            evidence['rungs']['2'][-1].update(refused=True)
            total+=1
    assert covered==live and total==len(live),(covered-live,live-covered)
    evidence['adapter_entries']=sorted(live)
    evidence['stock_substitutions_refused']=total
    evidence['early_returns_refused']=total
