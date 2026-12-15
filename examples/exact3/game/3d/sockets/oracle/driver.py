"""Compile the pinned attachment fixtures and private renderer helpers."""
from pathlib import Path
import shutil
base=Path('sockets/oracle').resolve()
vectors={'attach':(32,32),'packed':(65,116),'moves':(128,408),'wrist':(1,0),'arm':(1,0),'listing':(2,16)}

def harvest(run,work,src,flags,update):
    draw=(src/'socket_draw.rs').read_text()
    scene=(src.parent/'tests/socket_scene/mod.rs').read_text()
    motion=(src/'socket_motion.rs').read_text()
    # Use the scene's attachment builder with its actual joint name.
    arm=(src.parent/'tests/animation_scene/mod.rs').read_text()
    shutil.copy(src.parent/'tests/arm.hex',work)
    (work/'scene.rs').write_text(
        'mod animation_scene {\n'+arm[arm.index('pub fn record()'):arm.index('pub fn setup(')].replace('../arm.hex','arm.hex')+'}\n'+
        '#[derive(Clone, Copy)]\n'+scene[scene.index('pub struct Args'):scene.index('components!')]+
        scene[scene.index('pub fn entity'):scene.index('impl Game for Scene')])
    (work/'socket.rs').write_text(draw[draw.index('fn encoded('):draw.index('pub(super) fn frame')].replace('super::super::bytes::','bytes::')+
        'fn stamp(row:Row, attached:bool)->u32 {\n'+motion[motion.index('                let words = ['):motion.index('                if words != row.words')]+
        'words[1] }\n')
    producer=(src/'producer.rs').read_text()
    (work/'motion_body.rs').write_text(
        motion[motion.index('fn insert<T: Ord>'):motion.index('fn host_key(')]+
        'impl Owner {\n'+motion[motion.index('    fn pose_pair('):motion.index('    fn evaluate(')]+'}\n'+
        producer[producer.index('fn mirrors('):producer.index('/// The rule a seed')])
    shutil.copy(base/'motion.rs',work)
    shutil.copy(src/'palette_bytes.rs',work/'bytes.rs')
    shutil.copy(base/'observe.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'observe.rs','-o','observe')
    run('./observe')
    for name,(n,size) in vectors.items():
        data=(work/(name+'.bin')).read_bytes()
        if size: assert len(data)==n*size,(name,len(data))
        p=base/(name+'.hex')
        if update:p.write_text(''.join(data[i:i+64].hex()+'\n' for i in range(0,len(data),64)))
        assert data==bytes.fromhex(p.read_text()),'socket drift in '+name

def cases(info,literal):
    info['vectors']={}
    code=''
    for name,(n,size) in vectors.items():
        data=bytes.fromhex((base/(name+'.hex')).read_text())
        if size:assert len(data)==n*size
        code+=literal('G3_JOINT_'+name.upper(),data)
        info['vectors'][name]=n
    return code+'\n'+(base/'replay.lsrk').read_text()

mutations=[
 ('(as_u64(index)<<32)|as_u64(generation)','(as_u64(generation)<<32)|as_u64(index)'),
 ('name_first: first, name_count: count','name_first: count, name_count: first'),
 ('overlay: 0, view: 0, offset_pose: 0','overlay: 1, view: 0, offset_pose: 0'),
 ('row.offset_pose=pose','row.offset_pose=0'),
 ('row.overlay=1','row.overlay=0'),
 ('row.view=view','row.view=0'),
 ('return word|0x20000000','return word&0x20000000'),
 ('return word&0xdfffffff','return word|0xdfffffff'),
 ('if dst.len<64: return 0','if dst.len<=64: return 0'),
 ('words.len!=0 and words.len!=12','words.len!=0 and words.len==12'),
 ('for i in 0..<64: dst[i]=0','for i in 0..<63: dst[i]=0'),
 ('if reset: return 64','if not reset: return 64'),
 ('dst[50]=128','dst[50]=127'),
 ('dst[51]=191','dst[51]=63'),
 ('dst[51]=63','dst[51]=191'),
]

mutations += [
 ('gd_fnv1a(b"AtJoint")','gd_fnv1a(b"atJoint")'),
 ('name: b"AtJoint", edit dst:', 'name: b"atJoint", edit dst:'),
 ('if reset or revision==0 or tick<last','if (reset and revision==0) or tick<last'),
 ('or revision==0 or tick<last','or revision!=0 or tick<last'),
 ('or tick<last: a=b','or tick<=last: a=b'),
 ('else if tick>last: a=next','else if tick>=last: a=next'),
 ('serial=serial+%1','serial=serial+%2'),
 ('action=action|2','action=action|4'),
 ('changed=not gm_pose_eq(a:, b: old) or','changed=not gm_pose_eq(a:, b: old) and'),
 ('if not gm_finite(m[i]): return 1','if gm_finite(m[i]): return 1'),
 ('host_scope!=0 and host_scope!=scope','host_scope!=0 or host_scope!=scope'),
 ('if same: return 3','if not same: return 3'),
 ('if chained: return 4','if not chained: return 4'),
 ('if not found: return 5','if found: return 5'),
 ('if refused: return 6','if not refused: return 6'),
 ('child and (blended or','child or (blended or'),
 ('blended or (not arrived and stand)','blended and (not arrived and stand)'),
 ('(not arrived and stand)','(arrived and stand)'),
 ('if arrived: return G3Progress(status: 9','if not arrived: return G3Progress(status: 9'),
 ('if size!=name.len: continue','if size==name.len: continue'),
 ('if b[names+first+j]!=name[j]','if b[names+first+j]==name[j]'),
 ('if equal: return G3Progress(status: 0, detail: 1','if not equal: return G3Progress(status: 0, detail: 1'),
 ('if at!=tick: phase=0x3f800000','if at==tick: phase=0x3f800000'),
 ('if still: stamp=0','if not still: stamp=0'),
 ('cached[0]==revision','cached[0]!=revision'),
 ('cached[1]==as_u64(key)','cached[1]!=as_u64(key)'),
 ('cached[2]==pose_revision','cached[2]!=pose_revision'),
 ('cached[3]==as_u64(stamp)','cached[3]!=as_u64(stamp)'),
 ('if g3_joint_mirror(a.s)!=g3_joint_mirror(b.s)','if g3_joint_mirror(a.s)==g3_joint_mirror(b.s)'),
 ('((s.x<zero)!=(s.y<zero))','((s.x<zero)==(s.y<zero))'),
 ('return ga_times(a: tmp.as_slice(), b: local.as_slice(), edit dst:)','return ga_times(a: local.as_slice(), b: tmp.as_slice(), edit dst:)'),
 ('if before!=after or old.len!=next.len','if before==after or old.len!=next.len'),
 ('if old[i]!=next[i]: return true','if old[i]==next[i]: return true'),
]
