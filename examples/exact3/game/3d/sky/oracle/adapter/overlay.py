"""Replace sky hooks only inside the disposable crate."""
from pathlib import Path
import re,os,shutil
here=Path(__file__).resolve().parent

def install(src,registry,entries,work):
    def listing(kind):
        reg=registry([('look',key,name) for k,key,name in entries if k==kind])
        return reg.replace('mod bridge; mod values_data;','').replace('g3_native::g3_list(', 'g3_native::g3_'+kind+'_list(')
    path=src/'bounce.rs'
    s=path.read_text()
    s=s[:s.index('components!')]+listing('bounce')+(here/'bounce.rs').read_text()+s[s.index('pub(crate) trait Bouncing'):]
    s=s[:s.index('impl Bouncing for State')]+(here/'bounce_state.rs').read_text()+s[s.index('#[cfg(test)]'):]
    s=s.replace('components, math::Vec3','math::Vec3').replace('#[cfg(not(exact_baked_shaders))]\nuse exact_game_core::data::{find, Replaced};','use g3_native as k;')
    path.write_text(s)
    path=src/'cloud_shadow.rs'
    s=path.read_text().replace('#[cfg(not(exact_baked_shaders))]\nuse exact_game_core::data::{find, Replaced};','use g3_native as k;').replace('components, Owner','Owner')
    s=s[:s.index('impl Default for CloudShadow')]+(here/'cloud.rs').read_text()+s[s.index('/// Single-source'):]
    s=s[:s.index('components!')]+listing('cloud')+s[s.index('pub use self::list'):]
    shutil.copy(work/'cloud_source.wgsl',src)
    s=s[:s.index('pub const CLOUD_SHADOW_WGSL: &str = r#')]+ 'pub const CLOUD_SHADOW_WGSL:&str=include_str!("cloud_source.wgsl");\n'+s[s.index('#[derive(Default)]'):]
    s=s[:s.index('impl CloudShadows {')]+(here/'weather.rs').read_text()
    path.write_text(s)
    path=src/'ibl.rs'
    s=path.read_text().replace('#[cfg(not(exact_baked_shaders))]\nuse exact_game_core::data::Replaced;','')
    s=s[:s.index('const MAX_WIDTH:')]+(here/'ibl.rs').read_text()+s[s.index('pub(crate) struct Ibl'):]
    s=s[:s.index('impl Ibl {')]+(here/'image.rs').read_text()
    path.write_text(s)
    path=src/'presets.rs'
    s=path.read_text()
    s=s[:s.index('impl Environment {')]+s[s.index('#[derive'):s.index('impl Lighting {')]+(here/'lighting.rs').read_text()+s[s.index('#[cfg(test)]'):]
    path.write_text(s)
    return ['bounce.rs','cloud_shadow.rs','ibl.rs','presets.rs']

def scenes(run,work,game):
    trace=work/'sky-entries.tsv'
    trace.unlink(missing_ok=True)
    os.environ['G3_SKY_ENTRIES']=str(trace)
    try:
        out=run('cargo','test','--offline','--locked','-p','exact-game-3d','--lib','--','bounce::tests::','presets::tests::','--test-threads=2',cwd=game,merged=True)
        out+=run('cargo','test','--offline','--locked','-p','exact-game-3d','--test','suite','--','cinematic_hooks::','ibl_and_surface_fx::','--test-threads=2',cwd=game,merged=True)
    finally:
        del os.environ['G3_SKY_ENTRIES']
    entries={name:set() for name in re.findall(r'(?m)^test ([\w:]+)(?: - should panic)? \.\.\. ok$',out)}
    for line in trace.read_text().splitlines():
        test,entry=line.split('\t')
        entries[test].add(entry)
    assert len(entries)>=13 and all(entries.values())
    assert {'g3_bounce_encode','g3_bounce_text','g3_cloud_shadow_packed','g3_cloud_sync','g3_cloud_text','g3_cloud_register','g3_cloud_until','g3_shadow_receiver_wgsl','g3_environment_map_from_bytes','g3_ibl_validate','g3_ibl_encode','g3_ibl_register','g3_ibl_text','g3_lighting_preset'}<=set().union(*entries.values())
    return dict(passed=len(entries),entries={k:sorted(v) for k,v in sorted(entries.items())})
