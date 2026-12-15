from itertools import product as p
f='src/native/fill.rs'
w='src/native/witness.rs'
b=[False,True]
top=2**64-1
points=[0,1,4095,4096,4097,16384,16385,131073,262144,262145,278528,524287,524288,524289,1048576,1048577,2**63,2**63+1,top]
room=extract(f,'        let most = self.ahead();','\n    }')
case('fh_fill_room',f,room,'''self.ahead(),!self.layout.files.is_empty(),{
            #[cfg(any(test, feature = "observe"))] { self.fill.seed == Seed::CommonRoom }
            #[cfg(not(any(test, feature = "observe")))] { false }
        },log.physical''',p([0,1048576],b,b,points),
     before='const UNIT:usize=4096;const LEAST:u64=2*(2*65536+8192);',
     answer=room.replace('self.ahead()','most').replace('!self.layout.files.is_empty()','runs')
         .replace('#[cfg(any(test, feature = "observe"))]','').replace('self.fill.seed == Seed::CommonRoom','common').replace('log.physical','physical'))
start=extract(f,'self.written_end()\n','\n    }')
case('fh_fill_start',f,start,'self.fill_end,self.durable,self.physical',
     p([0,4097,8192,top],[0,4096,16384,top],[0,1,4096,4097,8192,top]),
     before='const UNIT:usize=4096;',answer=start.replace('self.written_end()','filled.max(durable)').replace('self.physical','physical'))
short=extract(f,'room != 0','\n        })')
pairs=[]
for n in [0,1,4096,11534335,11534336,top]:
    for m in [0,1,16384,278528,1048576]:
        for start_at in [0,n,(n+m//2)&top,(n+m//2+1)&top,top]:
            pairs.append((m,False,False,n,n,start_at))
pairs.extend((278528,r,c,d,4096,4096) for r,c,d in p(b,b,[4096,4097]))
case('fh_fill_short',f,short,'room,log.fill_refused,log.chain().is_some(),log.durable,log.physical,start',pairs,
     before='const WAIT:u64=11<<20;',answer=short.replace('log.chain().is_none()','!chained').replace('log.fill_refused','refused').replace('log.',''))
case('fh_witness_reset',w,'window.as_ref().map(|w| w.debt) != debt',
     'window.is_some(),window.as_ref().map_or(0,|w| w.debt.0),window.as_ref().map_or(0,|w| w.debt.1),debt.is_some(),debt.unwrap_or_default().0,debt.unwrap_or_default().1',
     p(b,[0,1],[0,top],b,[0,1],[0,top]),answer='known.then_some((previous,synced)) != due.then_some((live,end))')
case('fh_witness_served',w,'w.requests += u64::from(known == Some(w.debt));',
     'w.requests,known.is_some(),known.unwrap_or_default().0,known.unwrap_or_default().1,w.debt.0,w.debt.1',
     p([0,7,8,top],b,[0,1],[0,top],[0,1],[0,top]),
     answer='count + u64::from(known.then_some((previous,synced)) == Some((live,end)))',replace='w.requests = CALL;')
limits=extract(w,'const REQUESTS:', '/// Why a witness')
case('fh_witness_deadline',w,'w.requests >= REQUESTS && !self.seeded_with("FloorAtIdleOnly")',
     'w.requests,self.seeded_with("FloorAtIdleOnly")',p([0,1,6,7,8,9,top],b),
     before=limits,answer='requests >= REQUESTS && !idle_only')
change(w,'match w.requests >= REQUESTS {','match crate::fh_calls::fh_witness_deadline(w.requests,false) {')
edge=[0,1,2,4194303,4194304,4194305,top]
case('fh_witness_before',w,'w.maintained + b.len() as u64 > MAINTAINED && !seeded',
     'w.maintained,b.len() as u64,seeded',p(edge,edge,b),
     before=limits,answer='maintained + size > MAINTAINED && !seeded')
case('fh_witness_charge',w,'w.maintained += b.len() as u64','w.maintained,b.len() as u64',p(edge,edge),
     answer='maintained + size',replace='w.maintained = CALL')
