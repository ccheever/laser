from pathlib import Path
import re, os
here=Path(__file__).resolve().parent

def install(src):
    file=src/'glow.rs'
    stock=file.read_text()
    stock=stock.replace('Glow { emissive }',
        'Glow { emissive: [emissive][g3_native::g3_glow_new(0).unwrap().track as usize] }')
    stock=stock[:stock.index('/// Refuses a track')]+stock[stock.index('impl Glows {'):stock.index('/// A track as the shader reads it')]
    file.write_text(stock+(here/'glow.rs').read_text())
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
    assert sum('g3_glow_drawn' in es for es in entries.values())>=3
    assert any('g3_glow_check' in es for es in entries.values())
    return {t:sorted(entries[t]) for t in sorted(entries)}
