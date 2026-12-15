"""Inject a single early return at each private or library adapter entry."""
import re,shutil
from pathlib import Path

def traced(root, work, h):
    shutil.copy(root/'oracle/trace.rs', h)
    src = (work/'tryabi/tryout.rs').read_text()
    src, count = re.subn(r'(let st = unsafe \{ laser_cli_[^\n]+;)',r'\1 crate::trace::hit();',src)
    assert count == src.count('pub fn cli_') and count > 0
    (h/'bindings.rs').write_text(src)

def check(root,work,rust,run,report):
    h=work/'sections/cli/src'
    probes=h/'probes'
    probes.mkdir(exist_ok=True)
    traced(root,work,h)
    shutil.copy(root/'oracle/bypass.rs',h)
    shutil.copy(root/'oracle/adapter/views.rs',probes)
    for name in ['card.md','concepts.md']:shutil.copy(rust/'contract/cli/src/vocab'/name,probes)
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
            early = '\nif std::env::args().nth(1).as_deref()==Some("'+name+'"){return Default::default();}\n'
            guard = 'let _guard = crate::RequireK(crate::trace::Trace::start());\n'
            if name == 'signature':
                guard += 'if std::env::args().nth(1).as_deref()==Some("stock"){return contract::functions::signature(f);}\n'
            source=source[:end]+early+guard+source[end:]
            names.append(name)
        ((h if file=='functions' else probes)/(file+'.rs')).write_text(source)
    run(2,'rustc','--edition=2021','-Adead_code','-Aunused_imports','-Cpanic=abort','-O','sections/cli/src/bypass.rs','-L','.','-lstatic=tryout','@commands.args','-o','private_bypass')
    run(2,'./private_bypass')
    for name in names:run(2,'./private_bypass',name,early=True)
    run(2,'./private_bypass','stock',early=True)
    report['private_bypasses']=len(names)
