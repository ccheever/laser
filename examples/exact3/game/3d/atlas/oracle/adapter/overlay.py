from pathlib import Path
import re,os
here=Path(__file__).resolve().parent
def install(src,registry,entries):
    reg=registry([('look',key,name) for kind,key,name in entries if kind=='atlas'])
    reg=reg.replace('mod bridge; mod values_data;','').replace('g3_native::g3_list(', 'g3_native::g3_local_shadow_list(')
    path=src/'local_shadows.rs'
    raw=path.read_text()
    s=raw[:raw.index('/// Named depth-atlas')].replace('components, ','').replace('#[cfg(not(exact_baked_shaders))]\nuse exact_game_core::data::{decimal, Replaced};','').replace('tan, Lerp, Pose, Vec3','Pose')
    s+='include!("atlas_constants.rs");\n'+raw[raw.index('/// Companion look'):raw.index('components!')]+reg
    s+=raw[raw.index('/// Configuration for'):raw.index('impl Default for LocalShadows')]
    s+=(here/'config.rs').read_text()+raw[raw.index('/// Observable per-frame'):raw.index('const TILE_BYTES:')]
    s+=raw[raw.index('pub(crate) type SocketLookup'):raw.index('pub(crate) static HOOKS:')]
    bank=here.parents[2]/'clusters/oracle/adapter'
    s+=(bank/'retain.rs').read_text().split('impl Lamps {',1)[0]
    s+='fn endpoint'+(bank/'pose.rs').read_text().split('fn endpoint',1)[1].split('fn interpolate',1)[0]
    path.write_text(s+(here/'state.rs').read_text()+(here/'hooks.rs').read_text())
    return ['local_shadows.rs']

def scenes(run,work,game):
    trace=work/'atlas-entries.tsv'
    trace.unlink(missing_ok=True)
    os.environ['G3_ATLAS_ENTRIES']=str(trace)
    try:
        out=run('cargo','test','--offline','--locked','-p','exact-game-3d','--test','suite','--','local_shadows::','--test-threads=2',cwd=game,merged=True)
    finally:
        del os.environ['G3_ATLAS_ENTRIES']
    entries={name:set() for name in re.findall(r'(?m)^test ([\w:]+)(?: - should panic)? \.\.\. ok$',out)}
    for line in trace.read_text().splitlines():
        test,entry=line.split('\t')
        entries[test].add(entry)
    assert len(entries)>=3 and all(entries.values())
    assert {'g3_atlas_validate','g3_atlas_register','g3_atlas_text','g3_atlas_frame','g3_atlas_seed','g3_atlas_sync','g3_atlas_pose','g3_local_shadows_fit'}<=set().union(*entries.values())
    return dict(passed=len(entries),entries={k:sorted(v) for k,v in sorted(entries.items())})
