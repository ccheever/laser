from itertools import product as p
from random import Random
rng=Random(49118)
f='src/native/segments.rs'
l='src/native/log.rs'
support.append('const UNIT:usize=4096;\n'+extract(l,'pub(super) const STEP','/// One log file').replace('pub(super) ',''))
bits=[False,True]
limit=12<<20
old=extract(f,'length > EXTENT','\n            {')
samples=[(length,start,b,stop) for length in (0,8192,limit-1,limit,limit+1) for start in (0,4096,length,length+1)
         for b,stop in [(False,0),(True,start),(True,start+1),(True,length),(True,length+1)]]
case('fh_segment_invalid',f,old,'length,from,until.is_some(),until.unwrap_or_default()',samples,
     before='let from=start;let until=bounded.then_some(stop);')
old=extract(f,'        let more = found.len()', ' {\n            return Err(damage(')
case('fh_segment_mismatch',f,old,'agree,found.len() as u64,named.len() as u64',p(bits,range(5),range(3)),
     before='let found=vec![();found as usize];let named=vec![();named as usize];',
     answer=old.replace('        if !agree','        !agree'),replace='        if CALL')
old=extract(f,'        let frozen = (root.logs[0]', '        let l = self.log(live)')
case('fh_segment_cover',f,old,'root.logs[0],root.files[0]==live,root.frames[0],root.frames[1]',
     [(n,s,a,b) for n,s,a in p([0,1,2],bits,[0,4096,1<<20]) for b in [0,a+8191,a+8192,a+8193]],
     answer=old.replace('root.logs[0]','number').replace('root.files[0] == live','same').replace('root.frames[0]','frozen').replace('root.frames[1]','live')+'need',
     replace='        let need=CALL;\n')
edge=[0,1,4096,8192,limit]
case('fh_segment_covered',f,'l.chain().is_some() || l.synced >= need','l.chain().is_some(),l.synced,need',p(bits,edge,edge),answer='scanned || synced>=need')
case('fh_segment_replace',f,'self.replace_for_record || l.physical > self.replace_at()','self.replace_for_record,l.physical,self.replace_at()',
     [(b,n+t,n) for b,n,t in p(bits,[8<<20,16<<20],[-1,0,1])],answer='forced || physical>threshold')
case('fh_segment_barrier',f,'(l.stream.open() || l.synced < l.physical) && !seeded','l.stream.open(),l.synced,l.physical,seeded',
     p(bits,edge,edge,bits),answer='(active || synced<physical) && !seeded')
case('fh_segment_allocation',f,'(bytes.len() as u64 + FLOOR_RESERVE).next_multiple_of(STEP)','bytes.len() as u64',
     [(i*(1<<20)-8192+j,) for i,j in p([1,2,11,12,13],[-1,0,1])]+[(rng.randrange(limit),) for _ in range(20)]+[(0,)],
     answer='(size+FLOOR_RESERVE).next_multiple_of(STEP)')
skip=extract(f,'        let freezing = self.slicing',' {\n            return Ok(())')
case('fh_segment_skip_flush',f,skip,'self.slicing,self.seeded("FreezeSyncs"),n,self.live_number()',p(bits,bits,range(3),range(3)),
     answer=skip.replace('self.slicing','slicing').replace('self.seeded("FreezeSyncs")','seed').replace('if freezing','freezing').replace('n != self.live_number()','number != current'),
     replace='        if CALL')
ordinary=extract(f,'self.live_logical() > UNIT','\n    }')
case('fh_segment_ordinary',f,ordinary,'self.live_logical(),self.log(self.live_file()).map_or(0,|l| l.physical),self.replace_at()',
     p([0,4095,4096,4097],[(8<<20)-1,8<<20,(8<<20)+1],[8<<20]),answer='logical>UNIT as u64 && physical>threshold')
case('fh_segment_empty',f,'self.replace_for_record && self.segs.len() == 1 && self.live_logical() == UNIT as u64',
     'self.replace_for_record,self.segs.len() as u64,self.live_logical()',p(bits,range(3),[0,4095,4096,4097]),
     answer='forced && count==1 && logical==UNIT as u64')
case('fh_compact_log',f,'self.segs.len() == 1 && self.root.frames[1] > REST_PREFIX && !self.seeded("IdleKeepsLog")',
     'self.segs.len() as u64,self.root.frames[1],self.seeded("IdleKeepsLog")',p(range(3),[(2<<20)-1,2<<20,(2<<20)+1],bits),
     answer='count==1 && frame>REST_PREFIX && !retain')
change(f,'use super::log::{Log, Seg, EXTENT, FLOOR_RESERVE, REPLACE, REST_PREFIX, STEP};','use super::log::{Log, Seg, EXTENT, REPLACE};')
