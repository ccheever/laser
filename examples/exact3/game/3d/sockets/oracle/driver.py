"""Compile the pinned attachment fixtures and private renderer helpers."""
from pathlib import Path
import shutil
base=Path('sockets/oracle').resolve()
vectors={'attach':(32,32),'packed':(65,116)}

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
