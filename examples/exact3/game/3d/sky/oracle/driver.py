"""Collect the private hooks from the pinned crate without changing test inputs."""
from pathlib import Path
import shutil
base=Path('sky/oracle').resolve()
vectors={'patches':(48,260),'bounce':(8,0),'lists':(2,16)}

def harvest(run,work,src,flags,update):
    raw=(src/'bounce.rs').read_text()
    head=raw[raw.index('#[derive'):raw.index('components!')]
    enc=raw[raw.index('impl DiffuseBounce {'):raw.index('pub(crate) trait Bouncing')]
    text=raw[raw.index('fn add_bounce('):raw.index('#[cfg(test)]')]
    (work/'bounce_body.rs').write_text(head+enc+text)
    shutil.copy(base/'observe.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'observe.rs','-o','observe')
    run('./observe')
    for name,(n,size) in vectors.items():
        data=(work/(name+'.bin')).read_bytes()
        if size:assert len(data)==n*size,(name,len(data))
        p=base/(name+'.hex')
        if update:p.write_text(''.join(data[i:i+64].hex()+'\n' for i in range(0,len(data),64)))
        assert data==bytes.fromhex(p.read_text()),'lighting drift in '+name

def cases(info,literal):
    info['vectors']={}
    code=''
    for name,(n,size) in vectors.items():
        data=bytes.fromhex((base/(name+'.hex')).read_text())
        if size:assert len(data)==n*size
        code+=literal('G3_SKY_'+name.upper(),data)
        info['vectors'][name]=n
    return code+'\n'+(base/'replay.lsrk').read_text()

mutations=[]
mutations += [
 ('gd_fnv1a(b"exact-game-3d::exact_game_3d::bounce")','gd_fnv1a(b"exact-game-3d::exact_game_3d::bounces")'),
 ('gd_fnv1a(b"DiffuseBounce")','gd_fnv1a(b"DiffuseBouncy")'),
 ('g3_values_name(name: b"DiffuseBounce"','g3_values_name(name: b"diffuseBounce"'),
 ('words[i]=p.x','words[i]=p.z'),
 ('words[i+1]=p.y','words[i+1]=p.x'),
 ('words[i+2]=p.z','words[i+2]=p.y'),
 ('words[i+3]=p.half_x','words[i+3]=p.half_z'),
 ('words[i+4]=p.red','words[i+4]=p.blue'),
 ('words[i+5]=p.green','words[i+5]=p.red'),
 ('words[i+6]=p.blue','words[i+6]=p.green'),
 ('words[i+7]=p.half_z','words[i+7]=p.half_x'),
 ('v>0x7f800000 and v!=0x80000000','v>=0x7f800000 and v!=0x80000000'),
 ('v>0x7f800000 and v!=0x80000000','v>0x7f800000'),
 ('not g3_values_finite(words[i+j])','g3_values_finite(words[i+j])'),
 ('light.patch_first>patches.len/8-4','light.patch_first>=patches.len/8-4'),
 ('(light.patch_first+j)*8','(light.patch_first+j)*7'),
 ('let err=g3_bounce_patch(p:, i: j*8','let err=g3_bounce_patch(p:, i: j*7'),
 ('if view: return 0','if not view: return 0'),
 ('if present: return 1','if present: return 2'),
 ('if same: return 2','if same: return 0'),
 ('if light: first=0','if light: first=1'),
 ('generation: 1, op: 21','generation: 1, op: 20'),
 ('let anchor=b"c += ambient * l[4].w"','let anchor=b"c += ambient * l[5].w"'),
 ('(1.0 - metallic) * (1.0 - ed) * base','(1.0 + metallic) * (1.0 - ed) * base'),
 ('n: as_u64(slot))','n: as_u64(slot)+1)'),
 ('at: end, src: b"u))"','at: end, src: b"u)"'),
 ('at: pos, src: shader)','at: pos, src: shader.take(0))'),
]
