"""Skip each native forwarding call individually, after a passing control."""
from pathlib import Path
import os,re,subprocess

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
    'file_compare':['collect','seal','missing','provenance'],
    'effect_compare':['effects','request','accept'],
    'strings':['script','web_fragment_document'],
    'refusal':['order'],
    'identity':['identity'],
}
names={x if x.startswith('web_') else 'web_publication_'+x for group in units.values() for x in group}
active=set()
for p in [*Path('oracle/adapter').glob('*.rs'),Path('oracle/adapter/run.py')]:
    active.update(re.findall(r'publication::(web_\w+)\(',p.read_text()))
assert active<=names,active-names
code=(work/'publication.rs').read_text()
for name in sorted(names):
    a=code.index('{',code.index('pub fn '+name+'('))+1
    code=code[:a]+f'''
if std::env::var("SKIP_PUBLICATION").as_deref()==Ok("{name}") {{
    eprintln!("bypassed {name}");
    return Ok(Default::default());
}}
'''+code[a:]
out.write_text(code)
for unit,entries in units.items():
    source=(work if unit in ('scale','file_compare') else Path('oracle'))/(unit+'.rs')
    path=work/('skip_'+unit+'.rs')
    text=re.sub(r'\b1_000_000\b','256',source.read_text())
    text=text.replace('"adapter/effects.rs"', '"'+str(Path('oracle/adapter/effects.rs').resolve())+'"')
    path.write_text(text)
    exe=path.with_suffix('')
    flags=['@'+str(work/'rust.args')] if unit in ('scale','identity','file_compare') else []
    if unit=='file_compare': flags=['@'+str(work/'file.args')]
    if unit in ('refusal','identity'): flags+=['--cfg','compare']
    subprocess.run(['rustc','--edition=2021','-Awarnings',path,*flags,'-L',work,
                    '-lstatic=publication','-o',exe],env=env,check=True)
    subprocess.run([exe],env=env,check=True,stdout=subprocess.DEVNULL)
    for suffix in entries:
        name=suffix if suffix.startswith('web_') else 'web_publication_'+suffix
        r=subprocess.run([exe],env=dict(env,SKIP_PUBLICATION=name),capture_output=True,text=True)
        assert r.returncode==101 and 'bypassed '+name in r.stderr and 'assertion' in r.stderr,(name,r.stderr)
        print('skip refused',name,flush=True)

plain=dict(env,BINDINGS=str(work/'publication.rs'))
exe=work/'word_compare'
subprocess.run(['rustc','--edition=2021','-Awarnings','--cfg','compare','-O','oracle/bypass.rs',
                '-L',work,'-lstatic=publication','-o',exe],env=plain,check=True)
print('generated warning pairs and roots',subprocess.check_output([exe],env=plain,text=True).strip())
