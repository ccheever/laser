"""Replace attachment bodies only in the scratch workspace."""
from pathlib import Path
import os,re,shutil
here=Path(__file__).resolve().parent

def install(src):
    path=src/'sockets.rs'
    s=path.read_text()
    s=s[:s.index('impl AtJoint {')]+(here/'joint.rs').read_text()+s[s.index('components!'):]
    path.write_text(s)
    path=src/'socket_motion.rs'
    s=path.read_text()
    old='row.words[1] & !(1 << 29) | (u32::from(attached) << 29)'
    assert s.count(old)==1
    s=s.replace(old,'g3_native::g3_socket_words(row.words[1],attached).unwrap()')
    path.write_text(s)
    path=src/'socket_draw.rs'
    s=path.read_text()
    s=s[:s.index('fn encoded(')]+(here/'rows.rs').read_text()+s[s.index('pub(super) fn frame'):]
    s=s.replace('&encoded(matrix)','&encoded(matrix,false)').replace('&[0; 64]','&encoded(None,true)')
    path.write_text(s)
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
    assert {'g3_socket_words','g3_at_joint_new','g3_at_joint_offset','g3_at_joint_in_view','g3_socket_encode'}<=set().union(*entries.values())
    return dict(passed=len(entries),entries={t:sorted(entries[t]) for t in sorted(entries)})
