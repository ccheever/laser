from itertools import product as p
from random import Random
rng=Random(764912)
f='src/native/mod.rs'
b=[False,True]
top=2**64-1
hash_body=extract(f,'fn name_hash(', '/// The format 2 partition number')
# Reference folding uses the original Rust u128 implementation, with
# the preceding limb pair substituted for OFFSET on continuation calls.
support.append(hash_body.replace('bytes: impl','prior: Option<u128>, bytes: impl')
               .replace('fold(OFFSET,','fold(prior.unwrap_or(OFFSET),'))
reply='''let prior=(!(first && start)).then_some((u128::from(high)<<64)|u128::from(low));
    let mut prefix=Vec::new();
    if account && prior.is_none() {prefix.extend_from_slice(b"exact.account.v1");}
    if start && (account || first) {prefix.extend_from_slice(&length.to_le_bytes());}
    let hash=name_hash(prior,prefix.into_iter().chain(data.iter().copied()));
    if upper {(hash>>64) as u64} else {hash as u64}'''
segments=[]
for account,first,start,upper in p(b,repeat=4):
    for data in [b'',b'c',b'ab',b'com.exact.notes','é筆記'.encode(),bytes(range(64)),bytes([255])*11]:
        for n in [len(data),0x0807060504030201]:
            segments.append((account,first,start,n,data,top,top,upper))
    for low,high in p([0,1,2**32-1,2**63,top],[0,top]):
        segments.append((account,first,start,top,b'\x00\xffabc',low,high,upper))
# Multiplying an odd low limb by 315 barely carries at these points.
# Dropping just the bottom bit then changes the upper half.
for k in range(1,16):
    low=(k*(1<<64)+314)//315
    for at in [low-1,low,low+1]:
        segments.append((False,False,False,1,b'\x00',at,0,True))
# Exercise the original public entry points and the actual replacement
# bodies, including segmentation and empty loans, on all generated hashes.
arguments='account,part==0,at==0,s.len() as u64,loan,lo,hi,upper'
adapter=(oracle/'adapter/hash.rs').read_text()+'\n'
regular=extract(f,'pub fn collection_partition(', '\n#[cfg(test)]')
scoped=extract(f,'pub fn account_collection_partition(', '\npub struct NativeDirectory')
app=extract(f,'    name_hash(\n        (app_id.len()', '\n}')
account=extract(f,'    name_hash(\n        b"exact.account', '\n}')
app_k='    partition_parts(false,&[app_id,name])'
account_k='    partition_parts(true,&[app_id,issuer,subject,name])'
support.append('mod original {'+hash_body+regular+scoped+'pub fn leaf(data:&[u8])->u128{name_hash(data.iter().copied())}}')
support.append('mod ports {'+adapter.replace('CALL','crate::fh_calls::fh_partition_segment('+arguments+')')
               +regular.replace(app,app_k)+scoped.replace(account,account_k)+'pub fn leaf(data:&[u8])->u128{name_hash(data.iter().copied())}}')
case('fh_partition_segment',f,hash_body,arguments,segments,answer=reply,replace=adapter,
     generated='''let mut raw=[0u8;32];
        for j in 0..4 {raw[8*j..8*j+8].copy_from_slice(&seed.rotate_left(j as u32*13).to_le_bytes());}
        let account=i&1!=0; let first=i&2!=0;let start=i&4!=0;let upper=i&8!=0;
        let data=&raw[..(seed%33) as usize];let length=if i%3==0 {seed} else {data.len() as u64};
        let low=seed.reverse_bits();let high=seed.rotate_left(29);
        if omit.is_empty() {
            let leaf=if i<6 {vec![255;254+i]} else {data.to_vec()};
            assert_eq!(ports::leaf(&leaf),original::leaf(&leaf),"leaf {leaf:?}");
            let value=format!("{seed:016x}");
            let (left,right)=value.split_at((seed%17) as usize);
            let long;
            let app=if i<4 {
                long="a".repeat(65534+i)+"筆記"; &long[..]
            } else {left};
            let who=["","issuer","é","\\0","\\n","🦊"][i%6];
            let key=if i%3==0 {""} else {&value[..]};
            assert_eq!(ports::collection_partition(app,right),original::collection_partition(app,right),
                       "partition {app:?} {right:?}");
            assert_eq!(ports::account_collection_partition(app,who,key,right),
                       original::account_collection_partition(app,who,key,right),
                       "account {app:?} {who:?} {key:?} {right:?}");
        }''')
change(f,app,app_k)
change(f,account,account_k)
support.append(extract(f,'fn incarnation_name(', '/// The host\'s names'))
names=[b'',b'.stage',b'selector',b'selector.stage',b'selector.stag',b'selector.stage.stage',
       b'selector\0',b'.stage.stage',b'0'*31,b'a'*32,b'abcdef01'*4,b'0'*32+b'.stage',b'0'*32+b'.stage.stage',
       b'f'*32,b'F'*32,b'0'*33,b'g'*32,b'\xff',b'\xff.stage',b'\0'*249+b'.stage']
names.extend(bytes(rng.choice(b'abcdef0123456789') for _ in range(32))+suffix for suffix in [b'',b'.stage'] for _ in range(10))
generator='''let mut data=match i%7 {
    0=>b"selector".to_vec(),1=>format!("{:032x}",seed.reverse_bits() as u128).into_bytes(),
    2=>vec![b'0';(seed%256) as usize],3=>vec![],4=>seed.to_le_bytes().to_vec(),
    5=>b"selector.stage".to_vec(),_=>vec![b'f';32]};
    if seed>>63==0 {data.extend_from_slice(b".stage");}
    if (seed>>40)%3==0 {data.insert((seed as usize)%(data.len()+1),i as u8);}
    let leaf=&data[..];'''
case('fh_partition_name',f,extract(f,'    s == "selector"','\n}'),'s.as_bytes()',[(n,) for n in names],
     before='let s=std::str::from_utf8(leaf).unwrap_or_default();',generated=generator)
directory=extract(f,'fn partition_directory_name(', '/// The partition')
window='''fn partition_directory_name(path: &Path) -> Result<&std::ffi::OsStr, Refusal> {
    let name = path.file_name();
    let bytes = name.map_or(&[][..], std::ffi::OsStr::as_encoded_bytes);
    let window = &bytes[bytes.len().saturating_sub(256)..];
    match CALL {
        0 => Ok(name.unwrap()),
        1 => Err(damage("a partition directory needs a name")),
        2 => Err(damage("a partition directory name ends in .stage")),
        _ => unreachable!(),
    }
}
'''
args='name.is_some(),window'
support.append('''mod directory {
    use std::{ffi::OsStr,os::unix::ffi::OsStrExt,path::Path};
    type Refusal = &'static str;
    fn damage(s: Refusal)->Refusal {s}
    mod reference {
        use super::*;
''' + directory.replace('fn partition_directory_name(', 'pub(super) fn partition_directory_name(') + '''
    }
''' + window.replace('CALL','crate::fh_calls::fh_partition_forbidden('+args+')') + '''
    pub fn check(bytes:&[u8]) {
        let path=Path::new(OsStr::from_bytes(bytes));
        assert_eq!(partition_directory_name(path),reference::partition_directory_name(path),
                   "partition directory {path:?}");
    }
}''')
case('fh_partition_forbidden',f,directory,args,[(False,b'')]+[(True,n) for n in names],
     answer='if !present {1} else if leaf.ends_with(b".stage") {2} else {0}',replace=window,
     generated=generator+'''
     let present=i%9!=0;
     let path=match i%12 {
         0=>vec![],1=>b".".to_vec(),2=>b"/".to_vec(),3=>b"a/..".to_vec(),
         4=>[&data[..],b"/./"].concat(),5=>[&data[..],b".stage/"].concat(),
         6 if i<100=>[&vec![255;65536][..],b".stage"].concat(),
         _=>data.clone(),
     };
     directory::check(&path);''')
case('fh_partition_publish',f,'!fresh && !self.seeded("ParentSyncOnly")','fresh,self.seeded("ParentSyncOnly")',
     p(b,b),answer='!fresh && !parent_only')
case('fh_partition_clear',f,'fresh || republish','fresh,republish',p(b,b),answer='fresh || republished')
case('fh_partition_judge',f,'dir && judged && !unfinished','dir,judged,false',p(b,b,b),
     answer='if removing {directory && !early} else {directory && early}',replace='CALL && !unfinished')
change(f,'*dir && !judged && !unfinished','crate::fh_calls::fh_partition_judge(*dir,judged,true) && !unfinished')
