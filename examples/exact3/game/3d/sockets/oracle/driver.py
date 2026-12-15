"""Compile the pinned attachment fixtures and private renderer helpers."""
from pathlib import Path
import shutil
base=Path('sockets/oracle').resolve()
vectors={'attach':(32,32),'packed':(65,116),'moves':(128,408),'wrist':(1,0),'arm':(1,0),'listing':(2,16),'queue':(96,32),'project':(18,152),'shader':(1,0),'frames':(3,0)}

def harvest(run,work,src,flags,update):
    draw=(src/'socket_draw.rs').read_text()
    anim=(src/'animate_draw.rs').read_text()
    model=(src/'model_draw.rs').read_text()
    (work/'shader_body.rs').write_text(
        model[model.index('fn material_text('):model.index('pub(super) fn report(')]+
        anim[anim.index('pub(super) fn text('):anim.index('pub(super) fn frame(')]+
        draw[draw.index('pub(super) fn text<'):draw.index('fn encoded(')].replace('fn text<','fn socket_text<'))
    for name in ['text.rs','lit.wgsl','model.wgsl','model_sampling.wgsl','animate.wgsl','sockets.wgsl']:
        shutil.copy(src/name,work)
    shutil.copy(base/'shader.rs',work)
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
    (work/'frame_body.rs').write_text(
        'use super::bytes;\n'+motion[motion.index('fn insert<T: Ord>'):motion.index('fn host_key(')]+
        draw[draw.index('fn encoded('):draw.index('pub(super) fn report')].replace('super::super::bytes::','bytes::').replace('pub(super) fn frame','fn frame'))
    (work/'project_body.rs').write_text(
        'fn project(bytes:&[u8],part:usize,matrix:Matrix,view:&ViewMath)->Option<Option<Placed>>{\n'+
        draw[draw.index('    let record = exact_game_asset::model::ModelRecord'):])
    for name in ('frame.rs','projection.rs'):shutil.copy(base/name,work)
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
 ('if not gm_pose_eq(a:, b:): action=action|2','if not gm_pose_eq(a:, b:): action=action|4'),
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

mutations += [
 ('if previous: todo=todo|1','if not previous: todo=todo|1'),
 ('if present:\n\t\ttodo=todo|2','if not present:\n\t\ttodo=todo|2'),
 ('if fresh:\n\t\t\ttodo=todo|4','if not fresh:\n\t\t\ttodo=todo|4'),
 ('if not arrival: todo=todo|8','if arrival: todo=todo|8'),
 ('else if slotted: todo=todo|16','else if not slotted: todo=todo|16'),
 ('if scope==0 or scope==as_u64(view)+1: action=action|1','if scope==0 and scope==as_u64(view)+1: action=action|1'),
 ('if retained and tick>=at','if retained and tick>at'),
 ('if playing: action=action|8','if not playing: action=action|8'),
 ('if not queued: action=action|16','if queued: action=action|16'),
 ('scope==view or (not exact and scope==0)','scope==view or (exact and scope==0)'),
 ('if not retained: return 0','if retained: return 0'),
 ('if children==0: return 1','if children!=0: return 1'),
 ('if live and playing: return 6','if live or playing: return 6'),
 ('if old!=slot:\n\t\tif old','if old==slot:\n\t\tif old'),
 ('if old!=0xffffffff: action=1','if old==0xffffffff: action=1'),
 ('if slot!=0xffffffff: action=action|2','if slot==0xffffffff: action=action|2'),
 ('if host and changed: action=action|4','if host or changed: action=action|4'),
 ('if host: action=action|8','if not host: action=action|8'),
 ('if attached: action=action|16','if not attached: action=action|16'),
 ('return present and prior!=blended','return present or prior!=blended'),
 ('if arrival: return 0','if not arrival: return 0'),
 ('if look: todo=todo|2','if not look: todo=todo|2'),
 ('if restart or broken: todo=todo|4','if restart and broken: todo=todo|4'),
 ('as_u64(capacity)*64, remaining: 14','as_u64(capacity)*48, remaining: 14'),
 ('if slot<capacity: action=2','if slot<=capacity: action=2'),
 ('else if live: action=3','else if not live: action=3'),
 ('as_u64(slot)*64, remaining: 14','as_u64(slot)*48, remaining: 14'),
 ('if animated: return 4','if not animated: return 4'),
 ('if mapped: return 5','if not mapped: return 5'),
 ('b"model_vertex"): return 1','b"model_vertex"): return 2'),
 ('b"model_missing_vertex"): return 2','b"model_missing_vertex"): return 3'),
 ('b"lit_vertex"): return 3','b"lit_vertex"): return 0'),
 ('present and model==handle','present and model!=handle'),
 ('(b.read_u32_le(s[3]+96*material+40)&3)==2','(b.read_u32_le(s[3]+96*material+40)&3)!=2'),
 ('if part>=b.read_u32_le(16): return 2','if part>b.read_u32_le(16): return 2'),
 ('let pos=s[0]+(first+i)*36','let pos=s[0]+(first+i)*32'),
 ('local: xyz.as_slice(), view:, size: n, edit bounds:)!=0','local: xyz.as_slice(), view:, size: n, edit bounds:)==0'),
]

mutations += [
 ('if first==GD_NONE: return g3_model_refuse(1)','if first!=GD_NONE: return g3_model_refuse(1)'),
 ('if end==GD_NONE: return g3_model_refuse(1)','if end!=GD_NONE: return g3_model_refuse(1)'),
 ('as_u64(end)+2, remaining: 0','as_u64(end)+1, remaining: 0'),
 ('let first=gd_find(src:, pat: b"out.normal = ")','let first=gd_find(src:, pat: b"out.tangent = ")'),
 ('if kind==3: pos=gd_copy','if kind!=3: pos=gd_copy'),
 ('src: expr.take(end).tail(13)','src: expr.take(end).tail(12)'),
 ('socket_row(record.payload, (record.word1 & 0x20000000u)','socket_row(record.payload, (record.word1 & 0x10000000u)'),
 ('socket_point(socket, pose, at)','socket_point(socket, pose, ax)'),
 ('socket_point(socket, pose, deformation.position)','socket_point(socket, pose, deformation.normal)'),
 ('socket.flag.x < 0.0','socket.flag.x > 0.0'),
 ('socket.flag.x > 0.0','socket.flag.x < 0.0'),
 ('if kind==2: return gd_replace','if kind!=2: return gd_replace'),
 ('b"socket_row(record.word0,"','b"socket_row(record.word1,"'),
 ('replace: b"socket_vertex"','replace: b"broken_vertex"'),
 ('replace: b"socket_missing_vertex"','replace: b"socket_missing_verteX"'),
 ('replace: b"socket_stand_vertex"','replace: b"socket_stand_verteX"'),
 ('src: library)','src: library.take(0))'),
 ('as_u64(c)+16','as_u64(c)+17'),
 ('if size>as_u64(space): return G3Progress(status: 10','if size>=as_u64(space): return G3Progress(status: 10'),
 ('if pair.status!=0: return pair','if pair.status!=0: return g3_model_refuse(2)'),
 ('let code=g3_model_recode(src: third','let code=g3_model_recode(src: second'),
 ('if arena[2]!=third.len','if arena[2]==third.len'),
 ('p: 0, v: end-4','p: 0, v: end-3'),
 ('detail: end, completed: 3','detail: end, completed: 2'),
]

mutations.append(('if size>4294967295: return g3_model_refuse(5)', 'if size>=4294967295: return g3_model_refuse(5)'))
