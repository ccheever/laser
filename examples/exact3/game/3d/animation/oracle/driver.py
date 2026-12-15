"""Reproduce the crate's private clock and palette probes in scratch."""
from pathlib import Path
import shutil
base=Path('animation/oracle').resolve()
vectors={'clock':(434,92),'palette':(13,0)}

def harvest(run,work,src,flags,update):
    shutil.copy(src/'palette_bytes.rs',work/'bytes.rs')
    raw=(src/'animate_clock.rs').read_text()
    # Expose only the private rows and the two test entry points to the observer.
    raw=raw.replace('#[cfg(test)]\nmod tests {','pub mod tests {')
    raw=raw.replace('    #[test]\n    fn ','    pub fn ')
    raw=raw.replace('    previous: Option<FrameClips>,','    pub previous: Option<FrameClips>,')
    raw=raw.replace('    tick: Tick,','    pub tick: Tick,')
    line='fn check(pair: &ClockPair, previous: FrameClips, current: FrameClips) {'
    assert raw.count(line)==1
    raw=raw.replace(line,line+'\n        crate::observe(pair,previous,current);')
    (work/'clocks.rs').write_text(raw)
    shutil.copy(base/'observe.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'observe.rs','-o','observe')
    run('./observe')
    for name,(n,size) in vectors.items():
        data=(work/(name+'.bin')).read_bytes()
        if size: assert len(data)==n*size,(name,len(data))
        p=base/(name+'.hex')
        if update:p.write_text(''.join(data[i:i+64].hex()+'\n' for i in range(0,len(data),64)))
        assert data==bytes.fromhex(p.read_text()),'animation drift in '+name

def cases(info,literal):
    info['vectors']={}
    code=''
    for name,(n,size) in vectors.items():
        data=bytes.fromhex((base/(name+'.hex')).read_text())
        if size: assert len(data)==n*size
        code+=literal('G3_ANIM_'+name.upper(),data)
        info['vectors'][name]=n
    return code+'\n'+(base/'replay.lsrk').read_text()

mutations=[]
mutations += [
 ('previous: current, has_previous: 0','previous: 0, has_previous: 0'),
 ('if restart or tick<pair.tick','if restart and tick<pair.tick'),
 ('if tick!=pair.tick: return G3ClockPair','if tick==pair.tick: return G3ClockPair'),
 ('if pair.has_previous==0: return g3_clock_pair_new','if pair.has_previous!=0: return g3_clock_pair_new'),
 ('previous: pair.previous, has_previous: 1','previous: current, has_previous: 1'),
 ('if tick<=pair.tick: return pair','if tick<pair.tick: return pair'),
 ('current: pair.current, previous: pair.current','current: pair.current, previous: pair.previous'),
 ('pair.has_previous!=0 and (previous_moving','pair.has_previous!=0 or (previous_moving'),
 ('previous_moving or pair.previous!=pair.current','previous_moving and pair.previous!=pair.current'),
 ('if current_moving or moving','if current_moving and moving'),
 ('if tick>pair.tick: bits=bits|4','if tick>=pair.tick: bits=bits|4'),
 ('if (flags&2)!=0: return phase','if (flags&1)!=0: return phase'),
 ('pair.has_previous!=0 and f32_from_bits(phase)','pair.has_previous!=0 or f32_from_bits(phase)'),
 ('f32_from_bits(phase)<1.0','f32_from_bits(phase)<=1.0'),
 ('completed: as_u64(pair.previous), remaining: as_u64(phase)','completed: as_u64(pair.current), remaining: as_u64(phase)'),
 ('completed: as_u64(pair.current), remaining: 0','completed: as_u64(pair.current), remaining: as_u64(phase)'),
 ('var n=words.len/12','var n=words.len/13'),
 ('if n>dst.len/48: n=dst.len/48','if n>dst.len/48: n=dst.len/49'),
 ('for j in 0..<4: dst[i*4+j]','for j in 0..<3: dst[i*4+j]'),
 ('as_u8(x>>(j*8))','as_u8(x>>(j*7))'),
 ('return n*48','return n*47'),
]
