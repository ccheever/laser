"""Skip each native forwarding call individually, after a passing control."""
from pathlib import Path
import os,re,subprocess,dispatch

work=Path(os.environ['TMPDIR'])
src=Path(os.environ['RUST_TREE'])/'web/src'
env=dict(os.environ)
def private(name,text):
    dest=work/('skip_'+name.lower()+'.rs')
    dest.write_text(text)
    env['PRIVATE_'+name]=str(dest)

root=(src/'static_pages.rs').read_text()
a=root.index('pub(crate) fn valid_root')
private('ROOT',root[a:root.index('\n}',a)+2])
lib=(src/'lib.rs').read_text()
a=lib.index('format!("The full route session')
private('WARNING',lib[a:lib.index(',\n',a)])
entry=(src/'build_entry.rs').read_text()
stock=work/'stock_dispatch.rs'
stock.write_text(dispatch.split(entry)[0])
env.update(STOCK_DISPATCH=str(stock),MIXED_DISPATCH=str(dispatch.adapter))
a=entry.index('format!(',entry.index('let layout_warnings = lowered_warnings'))
private('LAYOUT',entry[a:entry.index('\n        })',a)])
for name in ['POLICY','TAG','SCRIPT','HISTORY','BUNDLE']:
    env['PRIVATE_'+name]=str(work/(name.lower()+'.rs'))
env.update(DIGEST_BODY=str(work/'digest.rs'),DELIVERY_FRAME=str(work/'frame.rs'),HAPTIC_JS=str(src/'press-haptic.js'),ORDER_BODY=str(work/'order.rs'))
out=work/'skip_bindings.rs'
env['BINDINGS']=str(out)
units={
    'bypass':['cover','fallback','admit','warning','layout_warning'],
    'scale':['route_css','regions','embed_start','embed_usage','module','summary','web_bundle_module'],
    'handoff':['page','cached','release_cache','notes','embed_request'],
    'file_compare':['collect','seal','missing','provenance'],
    'effect_compare':['effects','request','accept'],
    'strings':['script','web_fragment_document'],
    'refusal':['order'],
    'identity':['identity'],
    'compare':['web_valid_custom_element_tag'],
    'dispatch':['web_'+name for name in dispatch.names],
}
names={x if x.startswith('web_') else 'web_publication_'+x for group in units.values() for x in group}
active=set()
for p in [*Path('oracle/adapter').glob('*.rs'),Path('oracle/adapter/run.py')]:
    active.update(re.findall(r'(?:publication|k)::(web_\w+)\(',p.read_text()))
assert active<=names,active-names
code=(work/'publication.rs').read_text()
for name in sorted(names):
    a=code.index('{',code.index('pub fn '+name+'('))+1
    b=code.index('    Ok(out_ret)',a)
    change={
        'web_publication_cached':'out_ret.observe = !out_ret.observe',
        'web_publication_release_cache':'dev.assets ^= 1',
        'web_publication_notes':'dst[0] ^= 1',
        'web_publication_embed_request':'dst[0] ^= 1',
        'web_publication_page':'dst[0] ^= 1',
        'web_publication_embed_start':'out_ret.phase ^= 1',
        'web_publication_request':'out_ret.operation ^= 1',
        'web_publication_effects':'out_ret.epoch ^= 1',
        'web_publication_accept':'out_ret = !out_ret',
        'web_valid_custom_element_tag':'out_ret = !out_ret',
    }.get(name,'out_ret ^= 1')
    if name in units['dispatch']: change='out_ret.measure ^= 1'
    if name.removeprefix('web_publication_') in units['file_compare']:
        change='dst[4] ^= 1'
    code=code[:b]+f'''
if std::env::var("CHANGE_PUBLICATION").as_deref()==Ok("{name}") {{
    {change};
    crate::CHANGED.store(true, std::sync::atomic::Ordering::Relaxed);
    eprintln!("changed {name}");
}}
'''+code[b:]
    code=code[:a]+f'''
if std::env::var("SKIP_PUBLICATION").as_deref()==Ok("{name}") {{
    eprintln!("bypassed {name}");
    return Ok(Default::default());
}}
'''+code[a:]
out.write_text(code)
for unit,entries in units.items():
    source=(work if unit in ('scale','file_compare','handoff') else Path('oracle'))/(unit+'.rs')
    path=work/('skip_'+unit+'.rs')
    text=re.sub(r'\b1_000_000\b','256',source.read_text())
    text=text.replace('"adapter/effects.rs"', '"'+str(Path('oracle/adapter/effects.rs').resolve())+'"')
    prefix=Path('oracle/influence.rs').read_text()
    if unit=='compare':
        text=text.replace('"adapter/tag.rs"','"'+str(Path('oracle/adapter/tag.rs').resolve())+'"')
        text=text.replace('"tags.tsv"','"'+str(Path('oracle/tags.tsv').resolve())+'"')
        text=text.replace('valid_custom_element_tag(&tag),\n            adapter::valid_custom_element_tag(&tag),',
                          'adapter::valid_custom_element_tag(&tag),\n            valid_custom_element_tag(&tag),')
    if unit=='effect_compare':
        effects=Path('oracle/adapter/effects.rs').read_text()
        effects=effects.replace('assert!(publication::web_publication_accept(&mut state,&done).unwrap());',
                                'assert_eq!(publication::web_publication_accept(&mut state,&done).unwrap(),true);')
        text=text.replace('include!("'+str(Path('oracle/adapter/effects.rs').resolve())+'");',effects)
    if unit=='file_compare':
        # Use the forwarding module unchanged. Perturb only successful
        # bindings in the dedicated call before any direct ABI probes.
        prefix=prefix.split('fn observe')[0]+Path('oracle/file_influence.rs').read_text()
        text=text.replace('fn main() {','fn main() { if std::env::var_os("CHANGE_PUBLICATION").is_some() { file_probe(); }')
        text=text.replace('    large(700);','')
    path.write_text(prefix+text)
    exe=path.with_suffix('')
    flags=['@'+str(work/'rust.args')] if unit in ('scale','identity','file_compare','handoff') else []
    if unit=='file_compare': flags=['@'+str(work/'file.args')]
    if unit in ('refusal','identity'): flags+=['--cfg','compare']
    subprocess.run(['rustc','--edition=2021','-Awarnings',path,*flags,'-L',work,
                    '-lstatic=publication','-o',exe],env=env,check=True)
    alternate=work/('rust_answer_'+unit)
    alternate_source=path
    if unit=='file_compare':
        real=Path('oracle/adapter/files.rs').resolve()
        fake=work/'rust_missing.rs'
        real_code=real.read_text()
        assert real_code.count('pub fn missing(')==1
        fake.write_text(real_code.replace('pub fn missing(', 'fn forwarded_missing(')+
                        Path('oracle/rust_missing.rs').read_text())
        alternate_source=alternate.with_suffix('.rs')
        import json
        old=json.dumps(str(real),ensure_ascii=False)
        assert text.count(old)==1
        alternate_source.write_text(prefix+text.replace(old,json.dumps(str(fake),ensure_ascii=False)))
    subprocess.run(['rustc','--edition=2021','-Awarnings','--cfg','rust_answer',alternate_source,*flags,
                    '-L',work,'-lstatic=publication','-o',alternate],env=env,check=True)
    output=subprocess.check_output([exe],env=env,text=True)
    if unit=='dispatch':
        assert int(output)==44
        print('dispatch comparisons',int(output))
    for suffix in entries:
        name=suffix if suffix.startswith('web_') else 'web_publication_'+suffix
        r=subprocess.run([exe],env=dict(env,SKIP_PUBLICATION=name),capture_output=True,text=True)
        assert r.returncode==101 and 'bypassed '+name in r.stderr and 'assertion' in r.stderr,(name,r.stderr)
        print('skip refused',name,flush=True)
        def control(binary):
            result=subprocess.run([binary],env=dict(env,CHANGE_PUBLICATION=name),capture_output=True,text=True)
            assert 'changed '+name in result.stderr,(name,result.stderr)
            return result
        real=control(exe)
        assert real.returncode==17 and 'consumer observed '+name in real.stderr,(name,real.stderr)
        restored=control(alternate)
        assert restored.returncode==101 and 'consumer returned the Rust answer' in restored.stderr,(name,restored.stderr)
        print('replacement refused',name,flush=True)

plain=dict(env,BINDINGS=str(work/'publication.rs'))
exe=work/'word_compare'
subprocess.run(['rustc','--edition=2021','-Awarnings','--cfg','compare','-O','oracle/bypass.rs',
                '-L',work,'-lstatic=publication','-o',exe],env=plain,check=True)
print('generated warning pairs and roots',subprocess.check_output([exe],env=plain,text=True).strip())
