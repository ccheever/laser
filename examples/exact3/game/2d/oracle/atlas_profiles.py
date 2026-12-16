"""Compare the actual Atlas bodies under checked and unchecked arithmetic."""
from pathlib import Path

def program(crate,adapter):
    src=(crate/'src/atlas.rs').read_text()
    struct=src[src.index('#[derive',src.index('/// A texture a game')):src.index('impl Atlas {')]
    reference=src[src.index('impl Atlas {'):src.index('    pub(crate) fn region_uv_and_colour')]+'}'
    live=adapter[:adapter.index('    fn region(')]+'}'
    body=Path(__file__).with_suffix('.rs').read_text()
    # Inject F2 into an otherwise identical copy. Preserve every native
    # argument and run the pinned colour and pixel bodies after the call.
    method=live[live.index('    pub fn colour('):]
    prefix=method[:method.index('.unwrap();')+len('.unwrap();')]
    original=reference[reference.index('    pub fn colour('):].split('{',1)[1]
    fault=live[:live.index('    pub fn colour(')]+prefix+'\nstd::hint::black_box(value);'+original
    body=body.replace('// PINNED',struct+reference).replace('// ADAPTER',struct+live)
    return body.replace('// FAULT',struct+fault)

def compare(run,work,crate,flags=()):
    source=program(crate,(Path(__file__).parent/'adapter/atlas.rs').read_text())
    # Substitute only after a real, successful native call. Instrument
    # the generated binding in this isolated driver, never in the overlay.
    raw=(work/'abi/g2.rs').read_text()
    start=raw.index('pub fn g2_colour(')
    pos=raw.index('    Ok(out_ret)',start)
    assert 'laser_g2_colour(' in raw[start:pos] and 'from_status(st)?' in raw[start:pos]
    raw=raw[:pos]+'''    crate::HITS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if crate::INJECT.load(std::sync::atomic::Ordering::Relaxed) {
        out_ret = 0x9582da41;
    }
'''+raw[pos:]
    (work/'atlas_abi.rs').write_text(raw)
    (work/'profiles.rs').write_text(source)
    results={}
    for name,opts in [('release',['-O']),('dev',[]),('game_release',['-O','-Coverflow-checks=yes','--cfg','game_checked'])]:
        extra=[*flags,'--cfg','linked_game'] if name=='game_release' and flags else []
        run('rustc','--edition=2021',*opts,*extra,'-Lnative=.','-lstatic=g2','profiles.rs','-o','profiles')
        answer,count,probes=run('./profiles').splitlines()
        assert answer==('E0200(4294967295,4294967295,18446744039349813252,0)' if name=='release' else 'attempt to multiply with overflow')
        assert int(count)>0 and int(probes)>0
        results[name]=dict(overflow=answer,cases=int(count),discard_rejected=int(probes),linked_game=bool(extra))
    return results
