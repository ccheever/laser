from itertools import product as p
f='src/lib.rs'
b=[False,True]
top=2**64-1
counts=[0,1,5,6,7,2**32-1]
debt=extract(f,'            let fill = !self.service.serving()', '            if held {')
case('fh_debt_held',f,debt,'self.service.serving(),self.owes_fill(),self.service.held.get(),self.service.owed',
     p(b,b,counts,[0,1,top]),
     answer=debt.replace('self.service.serving()','serving').replace('self.owes_fill()','fill')
         .replace('self.service.held.get()','held').replace('debt::FILL_WAITS','6')
         .replace('self.service.owed','owed')+'held',
     replace='            let held=CALL;\n')
bulk=extract(f,'room == Err(Refusal::Busy)\n                    ||','\n            }')
case('fh_bulk_held',f,bulk,'room==Err(Refusal::Busy),self.service.owed,extent',p(b,[0,1,top],b),
     answer='if '+bulk.replace('room == Err(Refusal::Busy)','busy').replace('self.service.owed','owed')
       .replace('self.over_space(&request)','{return 2;}')+' {1} else {0}',
     replace='match CALL {1=>true,_=>self.over_space(&request)}')
near=extract(f,'        let space =\n            space.is_some_and','\n    }')
samples=list(p([0,1,top//2,top//2+1,top],[0,2,top-1,top],b,[0,1,1<<24,(1<<24)+1,top],[0,top]))
for ref in [0,1,2,2**32,top//3,top]:
    edge=((ref*3+(32<<20))&top)//2
    samples.extend((0,0,True,n,ref) for n in [edge,edge+1])
case('fh_near_bound',f,near,'records,self.options.replay_bytes,space.is_some(),space.unwrap_or_default().0,space.unwrap_or_default().1',samples,
     before='let space=present.then_some((physical,referenced));',answer=near.replace('self.options.replay_bytes','replay'))
case('fh_worker_turn',f,'self.service.held.get() + u32::from(self.service.waits.get())',
     'self.service.held.get(),self.service.waits.get()',p(counts,b),answer='held + u32::from(waits)')
case('fh_worker_rested',f,'result == Ok(false) && serving && !self.service.serving()',
     'result==Ok(false),serving,self.service.serving()',p(b,b,b),answer='done && served && !serving')
after=extract(f,'            if result == Ok(false) && !waits','\n        }\n        self.disk.settle(false, result)')
answer=after.replace('result == Ok(false)','done').replace('fill_skipped','skipped').replace('self.service.serving()','serving')
answer=answer.replace('!self.fill_due()', '!(if phase==0 {return 1;} else {due})')
answer=answer.replace('result = self.rest().map(|()| !skipped && self.fill_due());',
                      'if phase!=2 {return 2;} return if skipped {4} else {3};')
answer=answer.replace('result = Ok(self.fill_due());','return 3;')+'0'
# Reachable callback states only. Phase 2 follows a successful rest.
samples=list(p(b,b,b,b,[0],[False]))
samples+=list(p([True],[False],[False],b,[1],b))
samples+=list(p([True],[False],b,b,[2],[False]))
case('fh_after_slice',f,after,'result==Ok(false),waits,fill_skipped,self.service.serving(),phase,due',
     samples,answer=answer,replace='''            let (mut phase,mut due)=(0,false);
            loop {
                match CALL {
                    0 => break,
                    1 => {due=self.fill_due();phase=1;}
                    2 => match self.rest() {
                        Err(error) => {result=Err(error);break;}
                        Ok(()) => {phase=2;}
                    },
                    3 => {result=Ok(self.fill_due());break;}
                    4 => {result=Ok(false);break;}
                    _ => unreachable!(),
                }
            }''')
case('fh_ordinary_freeze',f,'ordinary && may_idle && !self.store.written().owes',
     'ordinary,may_idle,self.store.written().owes',p(b,b,b),answer='ordinary && idle && !owes')
case('fh_worker_flush',f,'flush_log || admission || ordinary_freeze','flush_log,admission,ordinary_freeze',
     p(b,b,b),answer='flush || admission || freeze')
edge=[0,1,2,65536,2**32,top-1,top]
case('fh_reply_room',f,extract(f,'self\n                .options\n                .replay_bytes',';\n            self.service.committed'),
     'self.options.replay_bytes,self.store.log_occupancy().0,debt::LIGHT_RECORD',
     p(edge,edge,[0,1,65536,top]),answer='limit.saturating_sub(records+light)')

assert Path('shared/wh_rate.lsrk').read_bytes()==Path('vendor/web-host/rate.lsrk').read_bytes()
browser='../web-host/src/debt.rs'
body=extract(f,'        let charge = u128::from(browser_debt::rate', '\n    }')
support.append('mod browser_debt {\n'+
    '\n'.join(line for line in source(browser).splitlines()
              if line.startswith(('pub(crate) const BASE:', 'pub(crate) const PER:', 'pub(crate) const THIRD:')))+
    '\n'+extract(browser,'pub(crate) fn rate(size:', '\n}')+'\n}}\nmod pool {pub const UNIT:usize=4096;}')
limit=11<<20
samples=[]
for size in [0,1,limit-1,limit,limit+1,2*limit-1,2*limit,4086*limit,4087*limit,top]:
    samples.append((size,False,0))
    rate=10+size//limit
    # ceil(product/4096)+2 is representable through this pressure.
    edge=((top-2)*4096)//rate-(1<<20)
    inputs={0,1,2,4094,4095,4096,4097,1<<20,8<<20,top-1,top}
    for one in [4096//rate,edge,edge//4096*4096]:
        inputs.update(v for v in [one-1,one,one+1] if 0<=v<=top)
    samples.extend((size,True,n) for n in sorted(inputs))
case('fh_browser_charge',f,body,'self.peak_size,true,self.options.backpressure_bytes',samples,
     answer='if !bound {return browser_debt::rate(size);}\n'+
        body.replace('self.peak_size','size').replace('self.options.backpressure_bytes','pressure'),
     replace='        CALL',
     generated='''let size=if i%4==0 {seed%115343360} else {seed};
        let bound=i%7!=0;
        let pressure=match i%5 {
            0=>seed.reverse_bits(),
            1=>seed.rotate_left(25)%4097,
            _=>{
                let edge=(u128::from(u64::MAX-2)*4096/u128::from(browser_debt::rate(size)))
                    .saturating_sub(1<<20).min(u64::MAX.into()) as u64;
                edge.saturating_sub(1).saturating_add((i%3) as u64)
            }
        };''')
# This module is included by path in file-host. The unchanged provider
# tree and the production Rust workspace are never edited.
change(browser,'BASE + size / PER','crate::fh_calls::fh_browser_charge(size,false,0)')
