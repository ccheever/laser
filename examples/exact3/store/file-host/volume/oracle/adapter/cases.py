from itertools import product as p
f='src/native/volume.rs'
b=[False,True]
top=2**64-1
edge=[0,1,4095,4096,4097,1048576,11534336,top-4095,top]
own=extract(f,'    let decimal =','\n}')
samples=[(prefix+num,) for prefix,num in p([b'',b'l',b'r',b'm',b'L',b'\xff'],
        [b'',b'0',b'1',b'9',b'10',b'00',b'01',b'+0',b'-1',b' 1',b'0\x00',b'0\xff',
         b'4294967294',b'4294967295',b'4294967296',b'4294967297',b'12345678901'])]
case('fh_own_name',f,own,'name.as_bytes()',samples,
     before='let Ok(name)=std::str::from_utf8(name) else {return false;};',
     generated='''let mut raw=match i%10 {
          0=>vec![],1=>vec![48;seed as usize%255],2=>format!("+{}",seed as u32).into_bytes(),
          3=>format!("0{}",seed as u32).into_bytes(),4=>format!("{}",(seed>>32)+1).into_bytes(),
          5=>format!("{}",4294967295u64+(seed%3)).into_bytes(),6=>seed.to_le_bytes().to_vec(),
          _=>format!("{}",seed as u32).into_bytes()};
        raw.insert(0,match (seed>>15)%5 {0|1=>108,2|3=>114,_=>i as u8});
        if (seed>>22)%3==1 {raw.insert(((seed>>30) as usize)%(raw.len()+1),i as u8);}
        let name=&raw[..];''')
case('fh_volume_has',f,'n < 2 || run || self.segs.contains_key(&n) || self.pending.contains(&n)',
    'n,run,self.segs.contains_key(&n),self.pending.contains(&n)',p([0,1,2,3,2**32-1],b,b,b),
    answer='number<2 || run || segment || pending')
case('fh_volume_known',f,'!run(e) || (!besides_runs && e.length.is_some())','run(e),besides_runs,e.length.is_some()',
    p(b,b,b),answer='!run || (!besides && measured)')
extent='(log.physical.next_multiple_of(UNIT as u64) + delta).saturating_add(kept)'
case('fh_needed_extent',f,extent,'log.physical,delta,kept',p(edge,edge,[0,8192,top]),
     before='const UNIT:usize=4096;',answer=extent.replace('log.physical','physical'))
admit=extract(f,'        if need > wait {','\n    }')
# Keep the original admission flow. The resize request is the observation.
probe=admit.replace('log.allocated','allocated').replace('Err(Refusal::Busy)','1').replace('Err(Refusal::Full)','2')
probe=probe.replace('self.names.resize(file, to).map_err(host_error)?;','return to;').replace('allocated = to;','').replace('Ok(())','3')
m=1<<20
args=[]
for a,n in p([0,m,11*m,top],[0,1,m-1,m,m+1,11*m,11*m+1,top]):
    gap=(((n+m-1)//m)*m-a)&top
    for free in [0,max(0,gap-1),gap,top]:
        for wait in [11*m,top]:
            args.append((n,wait,a,free))
case('fh_volume_admit',f,admit,'need,wait,log.allocated,available',args,before='const STEP:u64=1<<20;',answer=probe,
     replace='''        match CALL {
            1 => return Err(Refusal::Busy),
            2 => return Err(Refusal::Full),
            3 => (),
            to => {
                self.names.resize(file, to).map_err(host_error)?;
                log.allocated = to;
            }
        }
        Ok(())''')
case('fh_run_from',f,'written.next_multiple_of(UNIT as u64).max(entry.reserved)','written,entry.reserved',p(edge,edge),
     answer='written.next_multiple_of(4096).max(reserved)')
latch=extract(f,'match (result, first) {',';\n        if let (Err(e)')
case('fh_volume_latched',f,latch,'result.is_ok(),first.is_some()',p(b,b),
     before='let result=if success {Ok(())}else{Err(0)};let first=failed.then_some(1);',
     answer='('+latch+') == Err(1)',
     replace='if CALL {Err(first.unwrap())} else {result}')
settle=extract(f,'        if let Some(stop) = self.names.stop()','            for path in std::mem::take')
case('fh_volume_settle',f,settle,'stop.is_some(),result.is_err()',p(b,b),
     answer='if let Some(code) = stopped.then_some(1) {return code;} if refused {2} else {0}',
     replace='''        let stop=self.names.stop();
        let action=CALL;
        if action==1 {return Err(stop.unwrap());}
        if action==2 {
''')
case('fh_sweep_once',f,'!self.swept && !self.seeded("NoSweep")','self.swept,self.seeded("NoSweep")',
     p(b,b),answer='!swept && !disabled')
