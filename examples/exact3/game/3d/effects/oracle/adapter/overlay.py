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
    install_surface(src,registry,entries)
    install_particles(src,registry,entries)
    return ['glow.rs','effects.rs','particles.rs']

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

def install_surface(src,registry,entries):
    file=src/'effects.rs'
    stock=file.read_text()
    decl=stock[stock.index('/// World atmosphere parameters'):stock.index('impl Default for Atmosphere')]
    decl+=stock[stock.index('/// World-space triplanar'):stock.index('impl GrowTrack {')]
    decl=decl.replace('Debug, Default, PartialEq','Debug, PartialEq').replace('    #[default]\n','')
    rows=[('look',key,name) for kind,key,name in entries if kind=='atmo']
    listing=registry(rows).replace('mod bridge; mod values_data;','')
    listing=listing.replace('g3_native::g3_list(', 'g3_native::g3_effects_list(')
    listing+='pub use self::list as effects_list;\n'
    hooks=stock[stock.index('pub(crate) struct Hooks'):stock.index('#[cfg(not(exact_baked_shaders))]\nfn apply_translucency')]
    code="""use exact_game_core::{Owner, Tick, ViewId};
use exact_game_render_core::{Changes, PayloadId, Records, Registrar};
"""+decl+listing+hooks
    for name in ('key','surface'): code+=(here/(name+'.rs')).read_text()
    tests=stock[stock.index('#[cfg(test)]'):]
    file.write_text(code+tests)
    assert file.read_text().endswith(tests)

def surface_scenes(run,work,game):
    trace=work/'surface-entries.tsv'
    os.environ['G3_SURFACE_ENTRIES']=str(trace)
    try:
        result=run('cargo','test','--offline','--locked','-p','exact-game-3d','--test','suite',
                   '--','effects_and_particles::','--test-threads=2',cwd=game,merged=True)
        result+=run('cargo','test','--offline','--locked','-p','exact-game-3d','--lib',
                   '--','effects::tests::','--test-threads=2',cwd=game,merged=True)
    finally:
        del os.environ['G3_SURFACE_ENTRIES']
    matches=re.findall(r'(?m)^test ((?:(?:wave0_)?effects_and_particles|effects::tests)::\w+)(?: - should panic)? \.\.\. ok$',result)
    entries={t:set() for t in matches}
    assert len(entries)==12 and ' ... ignored' not in result, matches
    for line in trace.read_text().splitlines():
        test,entry=line.split('\t')
        entries[test].add(entry)
    assert any('g3_effects_forget' in es for es in entries.values())
    assert any('g3_effects_text' in es for es in entries.values())
    # The geometry-only case belongs to a different producer. Keep its
    # empty trace visible until shape construction enters joined K.
    wave=[es for t,es in entries.items() if t.startswith('wave0_')]
    assert len(wave)==5 and all(wave),entries
    assert sum('g3_emitter_check' in es for es in wave)==4
    assert any({'g3_particles_3d_sync','g3_particles_3d_until','g3_particles_3d_forget',
                'g3_particles_3d_report','g3_particles_3d_draw'}<=es for es in wave)
    assert any('g3_emitter_stream' in es and 'g3_particles_3d_sync' in es
               for t,es in entries.items() if t.startswith('effects_and_particles::'))
    return {t:sorted(entries[t]) for t in sorted(entries)}

def install_particles(src,registry,entries):
    file=src/'particles.rs'
    stock=file.read_text()
    imports=stock[stock.index('use exact_game_core::math'):stock.index('const PAYLOAD:')].replace('components, ','')
    decl=stock[stock.index('#[cfg(not(exact_baked_shaders))]'):stock.index('impl Emitter3D {')]
    decl=decl.replace('Debug, Default, PartialEq','Debug, PartialEq').replace('    #[default]\n','')
    rows=[('look',key,name) for kind,key,name in entries if kind=='particle']
    listing=registry(rows).replace('mod bridge; mod values_data;','')
    listing=listing.replace('g3_native::g3_list(', 'g3_native::g3_particles_list(')
    listing+='pub use self::list as particles_list;\n'
    symbols=[name for kind,_,name in entries if kind=='particle_symbol']
    assert len(symbols)==3
    listing+='const PARTICLE_SYMBOLS:[&str;3]=['+','.join('"'+s+'"' for s in symbols)+'];\n'
    file.write_text(imports+decl+listing+(here/'key.rs').read_text()+(here/'particles.rs').read_text())
