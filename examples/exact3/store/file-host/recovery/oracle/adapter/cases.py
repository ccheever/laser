from itertools import product as p
from random import Random
rng=Random(42931)
h='src/native/heads.rs'
o='src/native/open.rs'
b=[False,True]
max64=2**64-1
vals=[0,1,2,3,4096,8192,2**32,max64-2,max64-1,max64]
slots=extract(h,'(0..self.heads.len())','\n    }')
samples=[]
for first,durable,keep in p(range(5),repeat=3):
    gens=[rng.choice(vals) for i in range(4)]
    samples.append((first,durable,keep,True,True,True,True,*gens))
for mask in p(b,repeat=4):
    for a,d,k in [(4,4,4),(0,4,3),(4,1,2),(0,1,2),(4,4,0)]:
        samples.append((a,d,k,*mask,7,7,7,7))
for index in range(4):
    scores=[max64]*4
    scores[index]=2
    samples.append((4,4,4,True,True,True,True,*scores))
case('fh_head_slot',h,None,'',samples,
     before='''let opt=|i:u32|(i<4).then_some(i as usize);
         let (first,durable,keep)=(opt(anchor),opt(durable),opt(keep));
         let heads=[pa.then_some(ga),pb.then_some(gb),pc.then_some(gc),pd.then_some(gd)];''',
     answer=slots.replace('self.first_head','first').replace('self.heads','heads').replace('.map(|h| h.generation)','')+' as u32')
advance=extract(h,'self.head_generation\n','\n    }')
case('fh_head_generation',h,None,'',p(vals,vals),
     answer=advance.split('.ok_or_else')[0].replace('self.head_generation','current')+'.unwrap_or(u64::MAX)')
witness=extract(h,'match former {',';\n        self.put_head(witness')
case('fh_head_witness',h,None,'',p(range(5),range(5),range(4)),
     before='let former=(former<4).then_some(former); let first=(first<4).then_some(first);',
     answer=witness.replace('self.first_head','first').replace('self.spare_head(Some(slot), None)','spare'))
case('fh_durable_covers',h,None,'',p(*([[1,2]]*6+[b])),
     answer='present_head.then_some((generation,[a,b])).is_some_and(|(g,e)|g==root && e==[x,y])')
case('fh_head_offset',h,None,'',[(i,) for i in range(4)],
     before='const UNIT:usize=4096; const HEADS:usize=3; let slot=slot as usize;',
     answer=extract(h,'((HEADS + slot) * UNIT) as u64',', &bytes'))
case('fh_head_protect',h,None,'',p(range(5),b),
     answer='(durable<4).then_some(durable).filter(|_| !overwrite).unwrap_or(4)')
case('fh_head_resolved',h,None,'',[(v,) for v in b],answer='pending.then_some(()).is_none()')
pick=extract(h,'if self.seeded("RestsOnFirstHead")',';\n        let newest')
case('fh_resolve_slot',h,None,'',list(p(range(4),range(4),range(4),b))+[(4,4,s,r) for s,r in p(range(4),b)],
     before='if newest==4 {return 4}',
     answer=pick.replace('self.seeded("RestsOnFirstHead")','rests').replace('Ok(())','4')
     .replace('class.','').replace('self.spare_head(self.durable_head, Some(oldest))','spare')+';scratch')

adapter=(oracle/'adapter/heads.rs').read_text()
change(h,source(h),adapter)
host=(oracle/'volume.rs').read_text()
support.append((oracle/'compare.rs').read_text())
for module,body in [('original',source(h)),('candidate',adapter)]:
    support.append('mod '+module+' {\n'+host.replace('// HEAD_IMPLEMENTATION',body)+'\n}')

# All reachable completion prefixes. The generation observed after the
# first successful put has advanced by one.
samples=[]
for mode,target in p(range(3),range(4)):
    count=[2,4,3][mode]
    for completed in range(count+1):
        for fail in (b if completed else [False]):
            samples.append((mode,completed,fail,10,False,target))
    if mode!=2:
        samples.append((mode,0,False,10,True,target))
    for n in [max64-3,max64-2,max64-1,max64]:
        samples.append((mode,int(mode!=2),False,n,False,target))
samples.append((2,0,False,10,False,4))
case('fh_head_action',h,None,'',samples,
     answer='head_action(mode,completed,failed,current,pending,target)',
     generated='''
        let mode=(seed>>32) as u32%3;
        let target=(seed as u32>>4)%4;
        let current=match i%7 {0..=3=>u64::MAX-(i%7) as u64,_=>seed};
        head_history(mode,current,seed,i);
        let pending=false;
        let completed=if current>u64::MAX-3 {u32::from(mode!=2)}
                      else {(seed as u32>>7)%[3,5,4][mode as usize]};
        let failed=completed!=0 && seed&1!=0;''')
cert=extract(o,'match newer.and_then(|h| names(&h).map(|j| h.ends[j])) {',';\n        }\n        ends')
end='newer.and_then(|h| names(&h).map(|j| h.ends[j]))'
floor='l.chain().and_then(|r| r.floor)'
samples=[(apart,8192,known,head,intro,has,6144,frame,shared,live)
         for apart,known,intro,has,shared in p(b,repeat=5)
         for head,frame,live in [(4095,0,0),(8192,4096,0),(8193,0,0),(4096,8192,12288),(0,0,1)]]
case('fh_certified_end',o,cert,'apart,chain,newest.is_some(),newest.unwrap_or_default(),introduced,floor.is_some(),floor.unwrap_or_default(),root.frames[i],n==root.files[1],root.frames[1]',samples,
     before='const UNIT:usize=4096;',
     answer=cert.replace(end,'known.then_some(head)').replace(floor,'has_floor.then_some(floor)').replace('root.frames[i]','frame').replace('n == root.files[1]','shared').replace('root.frames[1]','live'),
     replace='{let newest='+end+'; let floor='+floor+'; CALL}')
case('fh_chain_named',o,'(h.files[1], h.ids[1]) == (live, root.ids[1]) && h.ends[1] == r.end && r.zero && !cut',
     'h.files[1],h.ids[1],live,root.ids[1],h.ends[1],r.end,r.zero,cut',p([1,2],[7,8],[1,2],[7,8],[0,1],[0,1],b,b),
     answer='(file,file_id)==(live,target_id) && end==actual && zero && !cut')
case('fh_recover_before_resume',o,'owed || chain.end + FLOOR_RESERVE > l.allocated','owed,chain.end,l.allocated',
     [(owed,end,total) for owed,end in p(b,[0,4096,8192]) for total in [end+8191,end+8192,end+8193]],
     before='const FLOOR_RESERVE:u64=8192;',answer='owed || end + FLOOR_RESERVE > allocated')
ready=extract(o,'match self.covered_chain() {',';\n        if ready')
case('fh_settle_open',o,ready,'covered.is_some(),covered.is_some_and(|r|r.fresh),unrecorded,rested,certified,previously_copied.is_some(),covered.is_some_and(|r|r.copied_end.is_some())',p(b,repeat=7),
     before='struct Chain{fresh:bool,copied_end:Option<(u32,u32)>} let previous_copy=previous.then_some((2,0));let chain=present.then_some(Chain{fresh,copied_end:copied.then_some((3,0))});',
     answer=ready.replace('self.covered_chain()','chain').replace('previously_copied','previous_copy').replace('=> true','=> 1').replace('=> false','=> 0').replace('self.resume_covered_group(chain, session, logical)?','session'),
     replace='''{
            let covered=self.covered_chain();
            match CALL {
                0=>false, 1=>true,
                action=>{
                    let chain=covered.unwrap();
                    let (session,logical)=if action==2 {previously_copied} else {chain.copied_end}.unwrap();
                    self.resume_covered_group(chain,session,logical)?
                }
            }
        }''')
