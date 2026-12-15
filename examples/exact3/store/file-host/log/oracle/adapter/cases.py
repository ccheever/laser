from itertools import product as p
from random import Random
rng=Random(29013)
f='src/native/log.rs'
field=extract(f,'        let field = |at: usize|','        Self {')
header=[bytes(range(32)),bytes(reversed(range(32))),bytes(32),bytes([255])*32]
header.extend(bytes(rng.randrange(256) for _ in range(32)) for _ in range(20))
case('fh_log_field',f,field,'&b[..32],at==16',p(header,[True,False]),
     before='let b=header;'+field,answer='if epoch {field(16)} else {field(24)}',
     replace='        let field = |at: usize| CALL;\n',
     generated='''let mut bytes=[0u8;32];for j in 0..4{bytes[8*j..8*j+8].copy_from_slice(&seed.rotate_left(11*j as u32).to_le_bytes());}
      let header=&bytes[..];let epoch=i%2==0;''')
edge=[0,1,4095,4096,8192,2**32,2**64-1]
case('fh_log_resume',f,'end + FLOOR_RESERVE','end',[(n,) for n in edge],before='const UNIT:usize=4096;'+extract(f,'pub(super) const FLOOR_RESERVE','pub(super) const REST_PREFIX').replace('pub(super) ',''))
case('fh_log_end',f,'self.physical = at + b.len() as u64;','at,b.len() as u64',p(edge,edge),
     replace='self.physical = CALL;',answer='start+size')
change(f,'seg.logical = at + b.len() as u64;','seg.logical=crate::fh_calls::fh_log_end(at,b.len() as u64);')
case('fh_log_allocated',f,'self.allocated.max(self.physical)','self.allocated,self.physical',p(edge,edge),answer='allocated.max(physical)')
case('fh_log_keep',f,'(at + n) as u64 > seg.logical','at as u64,n as u64,seg.logical',
     [(a,b,l) for a,b in p([0,4096,8192],[0,1,4096]) for l in [0,a+b,a+b+1,max(0,a+b-1)]],
     answer='!((at+size)>logical)',replace='!CALL')
method=extract(f,'    pub fn close(&mut self, file:', '    /// The first unit:')
support.append((oracle/'close.rs').read_text().replace('ORIGINAL',method))
traces=set()
for opened,floor in p([0,1],repeat=2):
    history=bytes([opened])+bytes(3*opened)+bytes([floor])+bytes(3*floor)
    for i in range(len(history)+1):
        traces.add(history[:i])
        if i<len(history):traces.add(history[:i]+b'\x02')
case('fh_log_close',f,method,'&replies',[(v,) for v in sorted(traces)],answer='closing::run(replies)',
     replace=(oracle/'adapter/close.rs').read_text(),
     generated='''let mut data=[0u8;8]; data[0]=(seed%2) as u8;
        let index=if data[0]==1 {4} else {1};
        data[index]=((seed>>5)%2) as u8;
        if i%3==1 {data[(seed>>6) as usize%8]=2;}
        let replies=&data[..i%9];''')
