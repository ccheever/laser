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

# Verify the staged web code.
runpy.run_path(str(oracle/"web_slots.py"))
# Compare the actual provider predicate to the Rust version reached by load.
web=(run.reference/'web/src/native/mod.rs').read_text()
start=web.index('pub fn slots_length(')
support.append('''
const UNIT:usize=4096;
const SLOTS:usize=7;
const VERSION:u8=4;
enum Refusal { UnsupportedFormat{version:u32}, Damaged }
fn damage(message:&str)->Refusal {
    assert_eq!(message,"invalid slots file length");
    Refusal::Damaged
}
'''+web[start:web.index('\n}',start)+2])
lengths=[0,1,4095,4096,4097,24575,24576,24577,28671,28672,28673,2**32,top]
case('fh_load_span',f,'length.min((SLOTS * UNIT) as u64)','length',[(n,) for n in lengths])
raw=extract(f,'        if !v.seeded("VersionUnchecked")', '        let slots = read_slots(')
case('fh_load_layout',f,raw,'length,version.is_err()',p(lengths,b),
     answer='''if version_failed {return 1;}
        match slots_length(length) {
            Ok(())=>0,
            Err(Refusal::UnsupportedFormat{version})=>65536+version,
            Err(Refusal::Damaged)=>131083,
        }''',
     replace='''        let version=if v.seeded("VersionUnchecked") {Ok(())}
                    else {exact_store_web::native::slots_version(&bytes)};
        match CALL {
            0=>(),
            1=>return Err(version.unwrap_err()),
            131083=>return Err(damage("invalid slots file length")),
            code=>return Err(Refusal::UnsupportedFormat{version:(code-65536).into()}),
        }
''')
epochs=[0,1,2,2**32,top-2,top-1,top]
epoch=extract(f,'        v.epoch = match requested.into()', '        (v.root, v.layout')
args='root.epoch,requested.is_some(),requested.unwrap_or(0)'
case('fh_load_epoch',f,None,'',p(epochs,b,epochs),
     answer='supplied.then_some(requested).unwrap_or_else(||recorded.saturating_add(1))')
case('fh_load_epoch_check',f,epoch,args,p(epochs,b,epochs),
     answer='match supplied.then_some(requested) {Some(e) if e<recorded=>1,Some(_)=>0,None=>2}',
     replace='''        let requested=requested.into();
        let value=crate::fh_calls::fh_load_epoch('''+args+''');
        match CALL {
            1=>return Err(Refusal::Superseded{requested:value,recorded:root.epoch}),
            2=>validate_epoch(value)?,
            _=>(),
        }
        v.epoch=value;
''')
