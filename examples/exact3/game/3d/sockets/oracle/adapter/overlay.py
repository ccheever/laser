"""Replace attachment bodies only in the scratch workspace."""
from pathlib import Path
import os,re,shutil
here=Path(__file__).resolve().parent

def install(src,registry,entries):
    path=src/'sockets.rs'
    s=path.read_text()
    s=s[:s.index('impl AtJoint {')]+(here/'joint.rs').read_text()+s[s.index('components!'):]
    reg=registry([('look',key,name) for kind,key,name in entries if kind=='joint'])
    reg=reg.replace('mod bridge; mod values_data;','').replace('g3_native::g3_list(', 'g3_native::g3_socket_list(')
    s=s.replace('components! { looks: [AtJoint] }',reg).replace('components, math::Pose','math::Pose')
    path.write_text(s)
    path=src/'socket_motion.rs'
    s=path.read_text()
    old='row.words[1] & !(1 << 29) | (u32::from(attached) << 29)'
    assert s.count(old)==1
    s=s.replace(old,'g3_native::g3_socket_words(row.words[1],attached).unwrap()')
    s=s[:s.index('    fn pose_pair(')]+'}\n'+(here/'resolve.rs').read_text()+s[s.index('#[path = "socket_draw.rs"]'):]
    s=s.replace('use exact_game_core::math::{Lerp, Vec3};','use exact_game_core::math::Vec3;')
    from .flow import motion,drawing
    path.write_text(motion(s))
    path=src/'socket_draw.rs'
    s=path.read_text()
    s='use super::*;\n'+(here/'shader.rs').read_text()+(here/'rows.rs').read_text()+s[s.index('pub(super) fn frame'):]
    s=s.replace('&encoded(matrix)','&encoded(matrix,false)').replace('&[0; 64]','&encoded(None,true)')
    path.write_text(drawing(s))
    return ['sockets.rs','socket_motion.rs','socket_draw.rs']

def scenes(run,work,game):
    trace=work/'socket-entries.tsv'
    os.environ['G3_SOCKET_ENTRIES']=str(trace)
    trace.unlink(missing_ok=True)
    names=['sockets::','socket_blended::','socket_bounds::','socket_changes::','socket_fallbacks::','socket_mirrors::','socket_work::']
    def cargo(*args):
        return run('cargo','test','--offline','--locked','-p','exact-game-3d','--test','suite',
                   '--',*args,*names,'--test-threads=2',cwd=game,merged=True)
    try:
        out=cargo()+cargo('--ignored')
    finally:
        del os.environ['G3_SOCKET_ENTRIES']
    entries={name:set() for name in re.findall(r'(?m)^test ([\w:]+)(?: - should panic)? \.\.\. ok$',out)}
    for line in trace.read_text().splitlines():
        test,entry=line.split('\t')
        entries[test].add(entry)
    assert all(any(t.startswith(prefix) for t in entries) for prefix in names)
    assert {'g3_socket_words','g3_at_joint_new','g3_at_joint_offset','g3_at_joint_in_view','g3_socket_encode','g3_socket_list','g3_socket_pose','g3_socket_evaluate','g3_socket_sample','g3_socket_node','g3_socket_matrix','g3_socket_changed','g3_socket_sync','g3_socket_frame','g3_socket_visible','g3_socket_host','g3_socket_row','g3_socket_stand','g3_socket_change','g3_socket_write','g3_socket_pipeline','g3_socket_arrived','g3_socket_open','g3_socket_project','g3_socket_shader'}<=set().union(*entries.values())
    return dict(passed=len(entries),entries={t:sorted(entries[t]) for t in sorted(entries)})

def extras(run,work,game):
    root=game/'3d'
    raw=(root/'examples/socket_lamps_wasm.rs').read_text()
    body=raw[raw.index('    let mut bytes'):raw.index('    Box::leak')]
    (root/'socket_browser.rs').write_text('fn browser(frames:&[exact_gpu_device::Frame])->Vec<u8>{\n'+
        body.replace('socket_scene::light_frames()', 'frames')+'out\n}\n')
    shutil.copyfile(here/'extra.rs',root/'g3_sockets.rs')
    with (root/'Cargo.toml').open('a') as f:
        f.write('\n[[test]]\nname="g3_sockets"\npath="g3_sockets.rs"\n')
    trace=work/'carried-entries.tsv'
    os.environ['G3_SOCKET_ENTRIES']=str(trace)
    trace.unlink(missing_ok=True)
    try:
        out=run('cargo','test','--offline','--locked','-p','exact-game-3d','--test','g3_sockets',
                '--','--test-threads=1',cwd=game,merged=True)
    finally:
        del os.environ['G3_SOCKET_ENTRIES']
    assert '1 passed; 0 failed' in out and 'test carried_frames ... ok' in out
    entries=set()
    for line in trace.read_text().splitlines():
        test,entry=line.split('\t')
        assert test=='carried_frames'
        entries.add(entry)
    assert {'g3_socket_frames','g3_socket_matrix','g3_socket_shader','g3_socket_write'}<=entries
    return dict(carried_frames=sorted(entries))
