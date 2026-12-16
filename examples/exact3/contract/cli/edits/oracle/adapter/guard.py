"""Fail a build if one of the reviewed Rust bridges is bypassed.

Check the complete installed sources. Checking just for the presence of
a call misses a bridge which calls K, discards the result and returns Rust.
This is a source-integrity check, separate from the runtime comparisons.
"""
from pathlib import Path
import json,hashlib,re
from group_runner import evidence,work,rust,run
from adapter.suite import adapter,src

def functions(text):
    # Methods start and end at the same indentation. Qualify JSON
    # methods by their enclosing type to disambiguate the three writers.
    pattern=r'^( *)(?:pub(?:\([^)]*\))? )?fn (\w+)(?:<[^>]+>)?\('
    for match in re.finditer(pattern,text,re.M):
        end=text.index('\n'+match[1]+'}',match.end())+len(match[1])+2
        name=match[2]
        if name=='to_json_value':
            name=text[:match.start()].rsplit('impl ',1)[1].split()[0]+'_'+name
        yield name,text[match.start():end]

def entries():
    for relative in ('formatting.rs','migrate.rs','migrate_styles.rs','migrate_styles/css.rs',
                     'edits.rs','edits/slate_legacy.rs'):
        original=(rust/'contract/cli/src'/relative).read_text()
        current=(src/relative).read_text()
        old=dict(functions(original))
        for name,body in functions(current):
            if name in ('attr_flags','replacement'): continue # internal glue
            if name not in old or body==old[name]: continue
            if 'cli_k::' in body or name in ('slate_legacy_fix','record_copy_replacement','node','inline','expression'):
                yield relative,name,body,old[name]

def hashes():
    return {str(p.relative_to(src)):hashlib.sha256(p.read_bytes()).hexdigest()
            for p in sorted(src.rglob('*.rs')) if p.relative_to(src).as_posix() in
            ('formatting.rs','migrate.rs','migrate_styles.rs','migrate_styles/css.rs',
             'edits.rs','edits/slate_legacy.rs')}

def check():
    approved=json.loads((adapter/'installed.json').read_text())
    assert hashes()==approved,'installed bridge source differs from reviewed code'
    group=list(entries())
    assert group
    refused=[]
    # Build one small Rust integrity probe per entry against the exact
    # bridge input. The mutant restores just that function from the pin.
    probe=work/'guard.rs'
    probe.write_text('''const fn equal(x:&[u8],y:&[u8])->bool{
    if x.len()!=y.len(){return false}
    let mut i=0;
    while i<x.len(){if x[i]!=y[i]{return false} i+=1;}
    true
}
const _:()=assert!(equal(include_bytes!("expected.rs"),include_bytes!("candidate.rs")),"adapter bypass");
''')
    command=['rustc','--crate-type=lib','--emit=metadata',probe.name]
    for relative,name,body,original in group:
        current=(src/relative).read_text()
        assert current.count(body)==1
        (work/'expected.rs').write_text(current)
        (work/'candidate.rs').write_text(current)
        run(3,'approve_'+name,command)
        (work/'candidate.rs').write_text(current.replace(body,original))
        log=run(3,'bypass_'+name,command,exits=(1,))
        assert 'E0080' in log and 'adapter bypass' in log
        # Also retain the entire K implementation in a dead branch and
        # use the stock answer. A call-presence check would accept it.
        def inside(text):
            return text[text.index('{')+1:text.rindex('}')]
        mixed=body[:body.index('{')+1]+'if false {'+inside(body)+'}'+inside(original)+'}'
        (work/'candidate.rs').write_text(current.replace(body,mixed))
        log=run(3,'discard_'+name,command,exits=(1,))
        assert 'E0080' in log and 'adapter bypass' in log
        refused.append(relative+'::'+name)
    evidence['adapter_integrity']={'entries':len(group),'refused':len(refused),'restored_bodies':refused,'discarded_answers':len(refused)}
