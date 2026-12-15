"""Reproduce the crate's private clock and palette probes in scratch."""
from pathlib import Path
import shutil
base=Path('animation/oracle').resolve()
vectors={'clock':(434,92),'palette':(13,0),'stage':(1,1200)}

def harvest(run,work,src,flags,update):
    upload=(src/'animate_upload.rs').read_text()
    (work/'stage_body.rs').write_text(upload[upload.index('fn stage('):upload.index('pub(super) fn frame(')])
    shutil.copy(base/'stage.rs',work)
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
mutations += [
 ('if registered: return g3_anim_refuse(1)','if not registered: return g3_anim_refuse(1)'),
 ('instances==0 or rows==0','instances==0 and rows==0'),
 ('slots>134217728/48/as_u64(rows)','slots>=134217728/48/as_u64(rows)'),
 ('as_u64(vertices)*20+4','as_u64(vertices)*20+3'),
 ('if weights>134217728','if weights>134217748'),
 ('if marked or not visible','if marked and not visible'),
 ('if n==dirty.len: return g3_anim_refuse(2)','if n==dirty.len: return g3_anim_refuse(1)'),
 ('if dirty[mid]<i: left','if dirty[mid]>i: left'),
 ('if left<n and dirty[left]==i','if left<n and dirty[left]!=i'),
 ('dirty[n-j]=dirty[n-j-1]','dirty[n-j]=dirty[n-j]'),
 ('dirty[left]=i','dirty[left]=n'),
 ('if fresh or weights!=revision','if fresh and weights!=revision'),
 ('if at!=revision: action=action|2','if at==revision: action=action|2'),
 ('return live and (not scoped or scope==view)','return live and (scoped or scope==view)'),
 ('return fresh or not known or old_revision!=revision','return fresh or known or old_revision!=revision'),
 ('old_revision!=revision or old_phase!=phase','old_revision==revision or old_phase!=phase'),
 ('or old_phase!=phase','or old_phase==phase'),
 ('nodes>words.len/12: return g3_anim_refuse(1)','nodes>=words.len/12: return g3_anim_refuse(1)'),
 ('if count>as_u64(stride)','if count>=as_u64(stride)'),
 ('or count>as_u64(dst.len/48)-row','or count>=as_u64(dst.len/48)-row'),
 ('if selected[i]>=nodes','if selected[i]>nodes'),
 ('let at=selected[i]*12','let at=i*12'),
 ('let start=as_u32(row)*48','let start=as_u32(row)*47'),
 ('words: words.tail(nodes*12)','words: words.tail(nodes*12+1)'),
 ('if start==end: return g3_anim_refuse(0)','if start!=end: return g3_anim_refuse(0)'),
 ('if has_last and last_end==start','if has_last and last_end!=start'),
 ('detail: 2, completed: last_start','detail: 2, completed: start'),
 ('if weights: return G3Upload','if not weights: return G3Upload'),
 ('offset: start, bytes: end-start','offset: start, bytes: end'),
]
