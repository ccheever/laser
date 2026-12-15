"""Compare the actual Atlas bodies under checked and unchecked arithmetic."""
from pathlib import Path

def program(crate,adapter):
    src=(crate/'src/atlas.rs').read_text()
    struct=src[src.index('#[derive',src.index('/// A texture a game')):src.index('impl Atlas {')]
    reference=src[src.index('impl Atlas {'):src.index('    pub(crate) fn region_uv_and_colour')]+'}'
    live=adapter[:adapter.index('    fn region(')]+'}'
    body=Path(__file__).with_suffix('.rs').read_text()
    return body.replace('// PINNED',struct+reference).replace('// ADAPTER',struct+live)

def compare(run,work,crate):
    source=program(crate,(Path(__file__).parent/'adapter/atlas.rs').read_text())
    (work/'profiles.rs').write_text(source)
    results={}
    for name,flags in [('release',['-O']),('dev',[]),('game_release',['-O','-Coverflow-checks=yes','--cfg','game_checked'])]:
        run('rustc','--edition=2021',*flags,'--extern','g2=libg2_native.rlib','profiles.rs','-o','profiles')
        answer,count=run('./profiles').splitlines()
        assert answer==('E0200(4294967295,4294967295,18446744039349813252,0)' if name=='release' else 'attempt to multiply with overflow')
        assert int(count)>0
        results[name]=dict(overflow=answer,cases=int(count))
    return results
