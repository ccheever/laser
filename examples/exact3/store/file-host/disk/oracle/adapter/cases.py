from itertools import product as p
from random import Random
rng=Random(63199)
file='src/disk.rs'
scan=extract(file,'            let Some(number) = name','                || !entry.file_type()')
# Keep the original OsStr -> UTF-8 -> u32 parser and its decimal round trip.
support.append('type FileNumber=u32;')
leaf=scan.strip().replace('continue;', 'return 4294967296;')+' { return 4294967297; } number as u64'
samples=[b'',b'+',b'0',b'1',b'9',b'10',b'00',b'01',b'0x',b'+0',b'+01',b'++',b'1+',b' 1',b'1 ',b'-1',b'12\0',b'/0',b'9:',b'\xff',b'\xc0\x80',
         b'4294967294',b'4294967295',b'4294967296',b'4294967297',b'+4294967295',b'+4294967296',b'0'*255,b'0'*245+b'4294967295']
samples += [str(rng.randrange(1<<33)).encode() for _ in range(24)]
case('fh_numbered_leaf',file,scan,'name.as_encoded_bytes()',[(s,) for s in samples],
     before='use std::os::unix::ffi::OsStrExt;let name=std::ffi::OsStr::from_bytes(name);',answer=leaf,
     replace='''            let parsed=CALL;
            if parsed==4294967296 {continue;}
            let number=parsed as FileNumber;
            if parsed==4294967297
''',generated='''let mut raw=match i%10 {
            0=>vec![],1=>vec![b'0';(seed as usize)%256],2=>format!("+{}",seed as u32).into_bytes(),
            3=>format!("0{}",seed as u32).into_bytes(),4=>format!("{}",(seed>>32)+1).into_bytes(),
            5=>format!("{}",4294967295u64+(seed%3)).into_bytes(),6=>seed.to_le_bytes().to_vec(),
            _=>format!("{}",seed as u32).into_bytes()};
        if (seed>>22)%3==1 {raw.insert(((seed>>30) as usize)%(raw.len()+1),i as u8);}
        let name=&raw[..];''')
edge=[0,1,2,4096,2**32,2**63,2**64-1]
case('fh_legacy_length',file,'volume.numbers[&file].len.max(at + written as u64)','volume.numbers[&file].len,at,written as u64',
    p(edge,edge,[0,1,2,4096]),answer='old.max(offset+written)')
case('fh_legacy_held',file,'self.held - file.len + len','self.held,file.len,len',
    [(a,b,c) for a,b,c in p(edge,repeat=3) if a>=b],answer='total-old+size')
case('fh_legacy_available',file,'stat.f_bavail.saturating_mul(stat.f_frsize)','stat.f_bavail,stat.f_frsize',
    list(p(edge,repeat=2))+[(2**63-1,2),(2**62-1,4),(2**62,4)],answer='blocks.saturating_mul(size)')
wait=extract(file,'        let wait = wait\n','        Self::take(fd, wait)')
# Detect the next operand reached by the original short-circuit condition.
case('fh_lease',file,wait,'wait,phase,found',
    [(w,phase,v) for w in [False,True] for phase in range(3) for v in [False,True]],
    answer=wait.replace('parent.join("selector").exists()', '(if phase==0 {return 1} else {phase==1 && found})').replace('path.symlink_metadata().is_ok_and(|meta| meta.is_symlink())','(if phase==1 {return 2} else {found})')+' if wait {3} else {0}',
    replace='''        let (mut phase,mut found)=(0,false);
        let wait=loop {
            match CALL {
                0=>break false,
                1=>{found=parent.join("selector").exists();phase=1;}
                2=>{found=path.symlink_metadata().is_ok_and(|meta| meta.is_symlink());phase=2;}
                3=>break true,
                _=>unreachable!(),
            }
        };
''')
case('fh_sync_names',file,'!new_numbered_name && !volume.new_writer_name && volume.parent_syncs == 0','new_numbered_name,volume.new_writer_name,volume.parent_syncs as u64',
     p([False,True],[False,True],edge),answer='!(!created && !writer && parents==0)',replace='!CALL')
serve=extract(file,'        if let Some(number) = remove {','        let (remove, create) = self.pending(requests);')
case('fh_disk_serve',file,serve,'remove.is_some(),create.is_some()',p([False,True],repeat=2),
     before='let remove=remove.then_some(1u32);let create=create.then_some(2u32);',
     answer=serve.replace('self.remove(number)?;', 'return number;').replace('self.create(number)?;', 'return number;')+'0',
     replace='''        match CALL {
            1=>self.remove(remove.unwrap())?,
            2=>{self.create(create.unwrap())?;}
            _=>{}
        }
''')
