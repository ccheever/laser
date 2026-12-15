"""Inject a single early return at each private or library adapter entry."""
import re,shutil
from pathlib import Path

def check(root,work,rust,run,report):
    h=work/'sections/cli/src'
    probes=h/'probes'
    probes.mkdir(exist_ok=True)
    shutil.copy(work/'tryabi/tryout.rs',h/'bindings.rs')
    shutil.copy(root/'oracle/bypass.rs',h)
    shutil.copy(work/'h/cli/src/raw_functions.rs',h)
    src=(rust/'contract/cli/src/vocab.rs').read_text()
    (h/'vocab.rs').write_text(src+'\npub fn projected()->Vec<String>{card::projected()}\npub fn whole_card()->String{card::card()}\n')
    names=[]
    for file,entries in [('functions','signature function functions names'),('card','section overrides function_lines tag_lines steps operations part_calls hows card'),('concepts','concepts contract')]:
        source=(root/'oracle/adapter'/(file+'.rs')).read_text()
        if file=='functions':
            original=(rust/'contract/cli/src/functions.rs').read_text()
            header=original[:original.index('/// The grammar,')]+original[original.index('/// One row'):original.index("/// The roster's signature:")]
            source=header+source.replace('#[cfg(test)]','').replace('fn names(','pub fn names(').replace('fn copied(','pub fn copied(')
        for name in entries.split():
            match=re.search(r'\bfn '+name+r'\([^{}]*\)[^{]*\{',source)
            assert match,name
            end=match.end()
            source=source[:end]+'\nif std::env::args().nth(1).as_deref()==Some("'+name+'"){return Default::default();}\n'+source[end:]
            names.append(name)
        ((h if file=='functions' else probes)/(file+'.rs')).write_text(source)
    run(2,'rustc','--edition=2021','-Adead_code','-Aunused_imports','-Cpanic=abort','-O','sections/cli/src/bypass.rs','-L','.','-lstatic=tryout','@commands.args','-o','private_bypass')
    run(2,'./private_bypass')
    for name in names:run(2,'./private_bypass',name,early=True)
    report['private_bypasses']=len(names)
