from pathlib import Path
import re, os
here=Path(__file__).resolve().parent

def install(src,registry,entries):
    file=src/'glow.rs'
    stock=file.read_text()
    decl=stock[stock.index("/// A solid's emission,"):stock.index('components! {')]
    decl=decl.replace('Glow { emissive }',
        'Glow { emissive: [emissive][g3_native::g3_glow_new(0).unwrap().track as usize] }')
    rows=[('look',key,name) for kind,key,name in entries if kind=='glow']
    listing=registry(rows).replace('mod bridge; mod values_data;','')
    listing=listing.replace('g3_native::g3_list(', 'g3_native::g3_glow_list(')
    listing=listing.replace('deadlines:None','deadlines:Some(exact_game_core::Keep::DEADLINES)')
    listing=listing.replace('impl Look for Glow {}', """
        impl Look for Glow {
            fn until(&self)->Option<exact_game_core::Tick> {
                let t=&self.emissive;
                let end=g3_native::g3_glow_until(t.start.0,t.ticks,t.phase.bits() as u32).unwrap();
                (end.status!=0).then_some(exact_game_core::Tick(end.completed))
            }
        }""")
    assert 'g3_glow_until' in listing and 'Keep::DEADLINES' in listing
    signature=stock[stock.index('pub(crate) trait Glowing'):stock.index("/// A producer's glows")]
    code="""use crate::Solid;
use exact_game_core::{Owner,Track};
use exact_game_render_core::{Changes,Registrar};
"""+decl+listing+signature
    for name in ('glow','key','glows'): code+=(here/(name+'.rs')).read_text()
    file.write_text(code)
    return ['glow.rs']

def scenes(run,work,game):
    trace=work/'glow-entries.tsv'
    os.environ['G3_GLOW_ENTRIES']=str(trace)
    try:
        result=run('cargo','test','--offline','--locked','-p','exact-game-3d','--test','suite',
                   '--','glow::','--test-threads=2',cwd=game,merged=True)
    finally:
        del os.environ['G3_GLOW_ENTRIES']
    entries={t:set() for t in re.findall(r'(?m)^test (glow::\w+)(?: - should panic)? \.\.\. ok$',result)}
    assert len(entries)==9 and ' ... ignored' not in result
    for line in trace.read_text().splitlines():
        test,entry=line.split('\t')
        entries[test].add(entry)
    assert all(entries.values()),entries
    assert sum('g3_glow_drawn' in es for es in entries.values())>=3
    assert any('g3_glow_check' in es for es in entries.values())
    return {t:sorted(entries[t]) for t in sorted(entries)}
