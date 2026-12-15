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
case('fh_head_slot',h,slots,
     'self.first_head.unwrap_or(4) as u32,durable.unwrap_or(4) as u32,keep.unwrap_or(4) as u32,'+
     ','.join(f'self.heads[{i}].is_some()' for i in range(4))+','+
     ','.join(f'self.heads[{i}].map_or(0,|h|h.generation)' for i in range(4)),samples,
     before='''let opt=|i:u32|(i<4).then_some(i as usize);
         let (first,durable,keep)=(opt(anchor),opt(durable),opt(keep));
         let heads=[pa.then_some(ga),pb.then_some(gb),pc.then_some(gc),pd.then_some(gd)];''',
     answer=slots.replace('self.first_head','first').replace('self.heads','heads').replace('.map(|h| h.generation)','')+' as u32',
     replace='CALL as usize')
advance=extract(h,'self.head_generation\n','\n    }')
case('fh_head_generation',h,advance,'self.head_generation,count',p(vals,vals),
     answer=advance.split('.ok_or_else')[0].replace('self.head_generation','current')+'.unwrap_or(u64::MAX)',
     replace='match CALL {u64::MAX=>Err(io::ErrorKind::StorageFull.into()), n=>Ok(n)}')
witness=extract(h,'match former {',';\n        self.put_head(witness')
case('fh_head_witness',h,witness,'former.unwrap_or(4) as u32,self.first_head.unwrap_or(4) as u32',p(range(5),repeat=2),
     before='let former=(former<4).then_some(former); let first=(first<4).then_some(first);',
     answer=witness.replace('self.first_head','first').replace('self.spare_head(Some(slot), None)','4'),
     replace='match CALL {4=>self.spare_head(Some(slot), None),i=>i as usize}')
case('fh_durable_covers',h,'h.root == self.root.generation && h.ends == ends','h.root,self.root.generation,h.ends[0],h.ends[1],ends[0],ends[1]',
     p([1,2],repeat=6),answer='generation==root && [a,b]==[x,y]')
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
