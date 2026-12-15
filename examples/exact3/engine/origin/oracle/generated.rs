// Differential tests against the unmodified Rust crate, collection-api
// and Rust slice/string operations. No mirror or adapter in this binary.
#[allow(dead_code)]
mod k { include!(env!("EO_ABI")); }
use exact_engine_origin::ClockEntries;
use exact_collection_api::{digest_id,origin::collection_id};

fn random(x:&mut u64)->u64 {
    *x^=*x<<13; *x^=*x>>7; *x^=*x<<17; *x
}
fn word(s:&[u8],at:usize)->u32 { u32::from_le_bytes(s[at..at+4].try_into().unwrap()) }
fn unhex(s:&str)->Vec<u8> {
    s.as_bytes().chunks_exact(2).map(|v|u8::from_str_radix(std::str::from_utf8(v).unwrap(),16).unwrap()).collect()
}
fn tokens(mut data:&[u8], query:&[u8])->u32 {
    while !data.is_empty() {
        if data.len()<4 {return 0}
        let n=word(data,0) as usize;
        data=&data[4..];
        if n>data.len(){return 0}
        if &data[..n]==query{return 1}
        data=&data[n..];
    }
    2
}
// Recombine the original test declarations with fresh collection names.
// Parse the admitted projection once to recover the Rust digest parts.
struct Schema { metadata:Vec<u8>, tail:Vec<u8>, parts:Vec<String>, want:Vec<u32> }
fn string(data:&[u8],p:&mut usize)->String {
    let n=word(data,*p) as usize;
    *p+=4+n;
    std::str::from_utf8(&data[*p-n..*p]).unwrap().to_string()
}
fn schemas()->Vec<Schema> {
    include_str!("observed.txt").lines().filter_map(|line|{
        let mut it=line.split_whitespace();
        if it.next()!=Some("catalog"){return None}
        let s=unhex(it.next().unwrap());
        let app=unhex(it.next().unwrap());
        let encoded=unhex(it.next().unwrap());
        let want:Vec<_>=encoded.chunks_exact(4).map(|a|word(a,0)).collect();
        let flags=word(&s,0);
        let mut p=28;
        let name=string(&s,&mut p);
        let tail=s[p..].to_vec();
        let mut fields=vec![];
        let mut names=vec![];
        for _ in 0..word(&s,8) {
            let scalar=match word(&s,p){2=>"number",3=>"bool",_=>"string"};
            if word(&s,p+4)!=0 {fields.push("option".to_owned())}
            p+=8;
            names.push(string(&s,&mut p));
            fields.push(names.last().unwrap().clone());
            let entity=string(&s,&mut p);
            let count=word(&s,p); p+=4;
            let members:Vec<_>=(0..count).map(|_|string(&s,&mut p)).collect();
            if !entity.is_empty(){fields.extend(["id".into(),entity,scalar.into()])}
            else if count!=0 {fields.extend(["enum".into(),count.to_string()]);fields.extend(members)}
            else {fields.push(scalar.into())}
        }
        let column=|index|names[(word(&s,index)-word(&s,4)) as usize].clone();
        let mut parts=vec![column(12)];
        if flags&64!=0 {
            let pair=word(&s,16)!=u32::MAX;
            let position=flags&4!=0;
            if pair||position {
                parts.extend(["served-v2",if pair{"2"}else{"1"},if position{"position"}else{"key"}].map(str::to_string));
                if pair {parts.push(column(16))}
            } else {parts.push("served".into())}
        }
        parts.extend(fields);
        assert_eq!(collection_id(std::str::from_utf8(&app).unwrap(),&name).unwrap(),want[0]);
        assert_eq!(digest_id(std::iter::once(name.as_str()).chain(parts.iter().map(String::as_str))).unwrap(),want[1]);
        Some(Schema{metadata:s[..28].to_vec(),tail,parts,want})
    }).collect()
}
fn main() {
    const SEED:u64=0x87a5_2103_433e_d471;
    let mut seed=SEED;
    let plans=schemas();
    let mut count=0;
    let mut invalid=0;
    let mut row_errors=0;
    for i in 0..1_000_000u32 {
        let start=seed;
        let r=random(&mut seed);
        let mut bytes=vec![0u8;match i%4096 {0=>4096,1=>255,2=>256,_=>(r%43) as usize}];
        for b in &mut bytes {*b=random(&mut seed) as u8}
        match i%16 {
            0=>bytes=b"exactTime".to_vec(),
            1=>bytes=b"AuThOrIzAtIoN".to_vec(),
            2=>bytes.splice(0..0,[33,0]).for_each(drop),
            3=>bytes=vec![(i/16) as u8],
            4=>bytes.extend(b"\r\n\0"),
            5=>bytes.clear(),
            6=>bytes=format!("λ{{{i}}}💡").into_bytes(),
            7=>bytes.extend([0xed,0xa0,0x80]),
            _=>{}
        }
        macro_rules! same {($actual:expr,$expected:expr)=>{assert_eq!($actual,$expected,"{} input {i} rng {start:#x} bytes {bytes:?}",stringify!($actual))}}
        same!(k::eo_wall(&bytes).unwrap(),bytes==b"exactTime");
        same!(k::eo_prohibited(&bytes).unwrap(),bytes.eq_ignore_ascii_case(b"Authorization"));
        same!(k::eo_elapsed(&bytes).unwrap(),bytes.chunks_exact(2).any(|op|op==[33,0]));
        let mut prefix=bytes.clone();
        let digest=match i%4 {0=>0xf6ad0ee2d476dd0cu64,1=>0xe9f77dbb023e964b,_=>r};
        if i%4!=3 {
            prefix.resize(12,0);
            prefix[4..].copy_from_slice(&digest.to_le_bytes());
            if i%17==0 {prefix.truncate(i as usize%12)}
        }
        let header=prefix.get(4..12);
        let reader=if header==Some(&0xf6ad0ee2d476dd0cu64.to_le_bytes()[..]){1}
            else if header==Some(&0xe9f77dbb023e964bu64.to_le_bytes()[..]){2}else{0};
        same!(k::eo_envelope(&prefix).unwrap(),reader);
        let c=ClockEntries::from_bits(r as u8);
        same!(k::eo_unbits(r as u32).unwrap(),c.bits() as u32);
        same!(k::eo_bits(c.wall,c.elapsed,c.wake).unwrap(),c.bits() as u32);
        same!(k::eo_clocks(c.wall,c.elapsed,c.wake).unwrap(),ClockEntries{elapsed:c.elapsed||c.wake,..c}.bits() as u32);
        let f=match i%32 {0=>-0.,1=>f64::NAN,2=>f64::INFINITY,3=>9_007_199_254_740_991.,4=>9_007_199_254_740_992.,_=>f64::from_bits(r)};
        same!(k::eo_launch(f).unwrap().to_bits(),if (0.0..=9_007_199_254_740_991.).contains(&f){f.to_bits()}else{0});
        same!(k::eo_signed(r as i64).unwrap(),(r as i64 as f64).to_bits());
        let at=(r>>16) as usize%9;
        let mut log=vec![0u8;at+bytes.len()+((r>>24)%7) as usize];
        let fits=log.len()>=at+4+bytes.len();
        same!(k::eo_store_cursor(&mut log,at as u32,&bytes).unwrap(),fits);
        let mut expected=vec![0;log.len()];
        if fits {expected[at..at+4].copy_from_slice(&(u32::try_from(bytes.len()).unwrap()).to_le_bytes());expected[at+4..at+4+bytes.len()].copy_from_slice(&bytes)}
        same!(&log,&expected);
        let mut record=Vec::new();
        for _ in 0..r%4 {record.extend(1u32.to_le_bytes());record.push(i as u8)}
        record.extend((u32::try_from(bytes.len()).unwrap()).to_le_bytes()); record.extend(&bytes);
        match (r>>8)%5 {
            0=>record.truncate((r as usize)%record.len()),
            1=>*record.last_mut().unwrap()^=1,
            2=>record[0]=255,
            _=>{}
        }
        same!(k::eo_cursor(&record,&bytes).unwrap(),tokens(&record,&bytes));
        same!(k::eo_resources(&record).unwrap(),match tokens(&record,b"exactTime"){0=>2,1=>1,_=>0});
        let cap=(at+bytes.len()+1).saturating_sub((r%3) as usize);
        let mut dst=vec![0;cap];
        let end=at+bytes.len();
        same!(k::eo_run(&mut dst,at as u32,&bytes).unwrap(),if end<=cap {end as u32}else{u32::MAX});
        if end<=cap {same!(&dst[at..end],&bytes)}
        // The first occurrence of every Set offset determines its one
        // read. Use the reference's ordered map and force collisions,
        // duplicate offsets, empty tables and short caller buffers.
        let n=bytes.len().min(23);
        let flags=&bytes[..n];
        let offsets:Vec<_>=flags.iter().enumerate().map(|(j,&b)|match i%5 {
            0=>u32::from(b%5),1=>u32::MAX,2=>u32::try_from(j).unwrap()*23,
            _=>u32::from(b)
        }).collect();
        let slots=match i%8 {0=>n.saturating_sub(1),1=>n,_=>2*n+1};
        let mut table=vec![0;slots];
        let mut first=vec![99;n];
        let mut wanted=first.clone();
        let mut by_offset=std::collections::BTreeMap::new();
        if slots>=n {
            for (j,(&offset,&tag)) in offsets.iter().zip(flags).enumerate() {
                wanted[j]=if tag==0 {0} else {*by_offset.entry(offset).or_insert(u32::try_from(j+1).unwrap())};
            }
        }
        let reads=if slots<n {u32::MAX} else {u32::try_from(by_offset.len()).unwrap()};
        same!(k::eo_set_places(&offsets,flags,&mut table,&mut first).unwrap(),reads);
        same!(first,wanted);
        let mut numbered=vec![0;n];
        let overflow=offsets.contains(&u32::MAX);
        same!(k::eo_write(3,&offsets,&mut numbered).unwrap(),if overflow{0x80000203}else{515});
        for (j,&offset) in offsets.iter().enumerate() {
            same!(numbered[j],offset.wrapping_add(1));
        }
        let place=match i%8 {0=>u32::MAX,1=>u32::MAX-1,_=>r as u32};
        let field=if place==u32::MAX {0} else {exact_engine_origin::field_number(place)};
        same!(k::eo_field_number(place).unwrap(),field);
        let mut code=[0;6];
        let shape=(r%5) as u32;
        let index=offsets.iter().position(|&elem|elem==shape).unwrap_or(n);
        same!(k::eo_window(&offsets,shape,place,&mut code).unwrap(),u32::try_from(index).unwrap());
        let [a,b,c,d]=place.to_le_bytes();
        same!(code,[6,a,b,c,d,40]);
        let ranked=r&2!=0;
        let mut kinds=vec![];
        let mut tags=vec![];
        let mut converted=vec![];
        for j in 0..1+r%9 {
            let x=random(&mut seed);
            let opt=x&8!=0;
            let kind=2+(x%3) as u8;
            kinds.push(kind+8*u8::from(opt));
            let tag=if opt && x&128!=0 {0}else if kind==2&&x&64!=0{2}else{kind+1};
            tags.push(tag);converted.push(tag+8*u8::from(opt));
            if j==0&&i%2==0 {tags[0]=(i/2) as u8}
        }
        if ranked {tags.push(if r&0x100!=0{1}else{0})}
        let version=if r&0x200!=0{1}else{(r>>25) as u32};
        let actual=if r&0x400!=0{i}else{i+1};
        let valid=actual==i&&version==1&&(!ranked||tags.last()==Some(&1))&&
            kinds.iter().zip(&tags).all(|(&a,&b)|matches!((a&7,b),(2,2|3)|(3,4)|(4,5))||a>=8&&b==0);
        let mut result=vec![0;kinds.len()];
        same!(k::eo_row(i,actual,version,ranked,&kinds,&tags,&mut result).unwrap(),valid);
        if valid {converted[0]=tags[0]|(kinds[0]&8);same!(result,converted)}else{row_errors+=1}
        let spec=&plans[(r as usize)%plans.len()];
        let name=format!("{}-{i}",["","\r\n","例","👩‍💻","\0","key","{[<>]}","\u{1f}"][i as usize%8]);
        let mut s=spec.metadata.clone();
        s.extend((u32::try_from(name.len()).unwrap()).to_le_bytes());s.extend(name.as_bytes());s.extend(&spec.tail);
        let shape=digest_id(std::iter::once(name.as_str()).chain(spec.parts.iter().map(String::as_str))).unwrap();
        same!(k::eo_shape_id(&s).unwrap(),shape);
        same!(k::eo_layout(&s).unwrap(),spec.want.len() as u64);
        same!(k::eo_position(&s).unwrap(),if s[0]&4!=0{spec.want[3]}else{0});
        let app=std::str::from_utf8(&bytes);
        let mut want=spec.want.clone();
        let mut got=vec![0;want.len()];
        let n=if let Ok(a)=app {want[0]=collection_id(a,&name).unwrap();want[1]=shape;u32::try_from(want.len()).unwrap()}
              else {invalid+=1;want.fill(0);0};
        same!(k::eo_descriptor(&s,&bytes,&mut got).unwrap(),n);
        same!(&got,&want);
        if n!=0 {want[1]=i}
        got.fill(0);
        same!(k::eo_catalog(&s,&bytes,i,&mut got).unwrap(),n);
        same!(&got,&want);
        count+=1;
    }
    println!("{SEED} {count} {invalid} {row_errors} {}",plans.len());
}
