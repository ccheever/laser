"""Keep the actual loops and strings of the Rust cases in the input harvester."""
from pathlib import Path
import re, shutil

def prepare(rust,oracle,work,profiles):
    src=rust/'contract/cli/src'
    for name in ('picker','orientationlock'):
        shutil.copyfile(src/(name+'.rs'),work/(name+'.rs'))
    (work/'snapshot').mkdir(exist_ok=True)
    shutil.copyfile(src/'snapshot/values.rs',work/'snapshot/values.rs')
    text=(src/'snapshot.rs').read_text()
    (work/'refusal.rs').write_text(text[text.index('fn refusal('):text.index('fn expression(')])
    shutil.copyfile(oracle/'harvest.rs',work/'harvest.rs')
    (work/'harvest.rs').write_text((work/'harvest.rs').read_text().replace('mod terminal;',f'#[path="{src}/terminal.rs"] mod terminal;'))
    (work/'view.rs').write_bytes((oracle/'adapter/view.rs').read_bytes()+(oracle/'qualified.rs').read_bytes())
    test=src.parent/'tests/it'
    orientation=(test/'orientationlock.rs').read_text()
    snippets=['fn fixtures(){']
    snippets.append('orient('+re.search(r'let src = (".*");',orientation)[1]+',None);')
    loops=orientation.split('fn a_literal_outside')[1].split('/// An app directory')[0]
    for body in re.findall(r'(for .*?let src = format!\(.*?;)',loops,re.S):
        snippets.append(body+'orient(&src,None);}')
    baked=orientation.split('fn the_bake_refuses_a_type')[1].split('fn the_bake_refuses_a_lock')[0]
    snippets.append(baked.split('{',1)[1].split('let error')[0])
    snippets.append('orient(&lock("landscape"),Some("portrait"));')
    snippets.append('for (manifest, word)'+baked.split('for (manifest, word)')[1].split('assert_eq!')[0]+'orient(&lock(word),manifest);}')
    snippets.append('let computed ='+baked.split('let computed =')[1].split('assert_eq!')[0]+'orient(computed,Some("portrait"));')
    snippets.append('for (_name, src)'+orientation.split('for (name, src)')[1].split('let error')[0]+'orient(src,None);}')
    for name,profile in [('terminal',3),('watch',4)]:
        if profile not in profiles: continue
        source=(src/(name+'.rs')).read_text().split('mod tests {')[1]
        for literal in re.findall(r'"(?:component |routes |style |use )(?:[^"\\]|\\.)*"',source):
            snippets.append(f'check({profile},{literal},Manifest::default());')
        if name=='watch':
            snippets.append('check(4,include_str!(concat!(env!("RUST_TREE"),"/apps/caltrain/watch.contract")),Manifest::default());')
    notes=(test.parent/'collection_port.rs').read_text().split('const NOTES: &str = ')[1].split('"#;')[0]+'"#'
    for profile in [3,4]:
        snippets.append(f'check({profile},{notes},Manifest::default());')
    audit=(test.parent/'audit_regressions.rs').read_text()
    case=audit.split('let bad_picker = ')[1].split('"#;')[0]+'"#'
    snippets.append('check(2,'+case+',Manifest::default());')
    # Observe the actual generated combinations at the fixture constructor.
    controls=(test/'control_roles.rs').read_text()
    names=re.findall(r'#\[test\]\s*fn (\w+)\(',controls)
    controls=controls.replace('#[test]','')
    start=controls.index('{',controls.index('fn app('))+1
    controls=controls[:start]+'\n    super::control(view,targets);\n'+controls[start:]
    (work/'controls.rs').write_text(controls+'\npub fn all(){'+' '.join(n+'();' for n in names)+'}')
    snippets.append('controls::all();')
    wake=(test/'wakelock.rs').read_text()
    snippets.append('wakelock('+re.search(r'let src = (".*");',wake)[1]+');')
    snippets.append(re.search(r'for value in .*?let src = format!\(.*?;',wake,re.S)[0]+'wakelock(&src);}')
    snippets.append('wakelock('+re.search(r'contract::compile\(("component .*?keepScreenOn.*?)\)',wake)[1]+');')
    snippets.append('}')
    (work/'fixtures.rs').write_text('\n'.join(snippets))
