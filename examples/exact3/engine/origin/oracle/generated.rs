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
include!("adapter/cursors.rs");

fn wide_inputs(){
    let mut seen=Cursors::default();
    let mut set=std::collections::HashSet::new();
    for n in [0,65535,65536,70000,16777215,16777216] {
        let text="x".repeat(n);
        let mut frame=vec![0;n+4];
        assert!(k::eo_store_cursor(&mut frame,0,text.as_bytes()).unwrap());
        assert_eq!(word(&frame,0) as usize,n);
        assert_eq!(k::eo_cursor(&frame,text.as_bytes()).unwrap(),1);
        assert!(!seen.contains(&text));
        seen.insert(text.clone());
        assert!(seen.contains(&text));
    }
    for i in 0..24000 {
        let text=format!("cursor-{}",i%16000);
        assert_eq!(seen.contains(&text),set.contains(&text));
        seen.insert(text.clone());
        set.insert(text);
    }
    assert_eq!(seen.frames.len(),set.len()+6);
    assert!(seen.rows.iter().map(|row|{
        let mut p=row.head;
        let mut n=0;
        while p!=0 {p=seen.rows[p as usize-1].link; n+=1}
        n
    }).max().unwrap()<32);
    for t in set {assert!(seen.contains(&t))}
    let sites:Vec<_>=(0..16000).flat_map(|i|[k::EoRange{offset:i*256,size:7};2]).collect();
    let mut rows=vec![k::EoSite::default();sites.len()];
    assert_eq!(k::eo_prepare(&sites,&mut rows).unwrap(),16000);
    assert!(k::eo_prepare(&sites,&mut rows[..16000]).is_err());
    assert_eq!(k::eo_prepare(&[],&mut []).unwrap(),0);
    assert_eq!(k::eo_executable(&[],1,7).unwrap(),(1<<63)|1);
    for i in 0..16000 {
        assert_eq!(k::eo_executable(&rows,i*256,7).unwrap(),1+u64::from(i));
        assert_eq!(rows[i as usize].code.offset,i*256);
    }
    let mut last=k::EoDoor{issued:u64::MAX-(1<<48)};
    let mut tail=vec![k::EoIssued::default();256];
    assert_eq!(k::eo_mint(&mut last,&mut tail,0xfffeffffffffff,3,0,0,41).unwrap(),u64::MAX);
    assert_eq!(k::eo_read(&tail,u64::MAX).unwrap(),41);
    assert_eq!(k::eo_mint(&mut last,&mut tail,0xffff0000000000,3,0,0,42).unwrap(),0);
    let mut book=k::EoDoor::default();
    let mut pages=vec![vec![k::EoIssued::default();k::eo_ticket_capacity().unwrap() as usize];3];
    for i in 0..768 {
        let page=i/256;
        assert_eq!(k::eo_reservation(book).unwrap(),page as u64);
        let t=k::eo_mint(&mut book,&mut pages[page],page as u64,3,0,0,i as u64).unwrap();
        assert_eq!(t,(1<<48)+i as u64);
        let at=k::eo_ticket_page(t).unwrap() as usize;
        assert_eq!(k::eo_read(&pages[at],t).unwrap(),i as u64);
    }
}

// Generate the logical plan and the expected parts together, independently
// of the K reader. Spread key indices through and beyond the enum records.
fn fresh(i:u32, mut r:u64)->Schema {
    fn push(bytes:&mut Vec<u8>,s:&str){
        bytes.extend((s.len() as u32).to_le_bytes());
        bytes.extend(s.as_bytes())
    }
    let n=2+(r%8) as u32;
    let key=i%n;
    let pair=r&16!=0;
    let ranked=r&32!=0;
    let served=pair||ranked||r&64!=0;
    let flags=64*u32::from(served)+4*u32::from(ranked);
    let other=(key+1)%n;
    let second=if pair {other+1}else{0};
    let start=i%43;
    let metadata=[flags,start,n,start+key,if pair{start+other}else{u32::MAX},u32::MAX,0]
        .into_iter().flat_map(u32::to_le_bytes).collect();
    let name=|j|format!("f{j}-λ-{i}");
    let mut parts=vec![name(key)];
    if pair||ranked {
        parts.extend(["served-v2",if pair{"2"}else{"1"},if ranked{"position"}else{"key"}].map(str::to_string));
        if pair {parts.push(name(other))}
    } else if served { parts.push("served".into()) }
    let mut tail=vec![];
    let total=n+u32::from(ranked);
    let mut want=vec![0,0,1,total,1+u32::from(pair),key+1,second,
        1+u32::from(pair&&!ranked),if ranked{total}else{key+1},0,if ranked{0}else{second},u32::from(served),0,1];
    for j in 0..n {
        let x=random(&mut r);
        let is_key=j==key||pair&&j==other;
        let opt=u32::from(served&&!is_key&&x&8!=0);
        let kind=if is_key{2+2*(x as u32&1)}else{[2,3,4,4][x as usize%4]};
        let entity=if kind!=3&&x&16!=0{"entity"}else{""};
        let count=if kind==4&&entity.is_empty(){[0u32,1,2,3,9,10,11,19,99,100][(x>>8) as usize%10]}else{0};
        tail.extend((kind as u32).to_le_bytes());
        tail.extend(opt.to_le_bytes());
        push(&mut tail,&name(j));push(&mut tail,entity);
        tail.extend(count.to_le_bytes());
        if opt!=0 {parts.push("option".into())}
        parts.push(name(j));
        if !entity.is_empty(){parts.extend(["id".into(),entity.into()])}
        if count==0 {parts.push(["number","bool","string"][kind as usize-2].into())}
        else {
            parts.extend(["enum".into(),count.to_string()]);
            for a in 0..count {
                let m=format!("m{a}");
                push(&mut tail,&m); parts.push(m);
            }
        }
        want.extend([j+1,if served&&is_key&&kind==2{1}else{kind},opt]);
    }
    if ranked {want.extend([total,0,0])}
    Schema{metadata,tail,parts,want}
}

fn main() {
    wide_inputs();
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
        let sites=match i%8 {0=>0,1=>u32::MAX as u64,2=>1<<32,3=>(1<<32)+1,4=>i64::MAX as u64,_=>r>>1};
        let checked=match i%3 {0=>sites,1=>sites.saturating_sub(1),_=>sites/2};
        let dynamic=r&1!=0;
        let configured=r&2!=0;
        let ok=r&4!=0;
        let done=1u64<<63;
        let step=if !ok {done+3} else if dynamic {done+2} else if checked<sites {checked+1}
            else {done+u64::from(configured)};
        same!(k::eo_style_host(dynamic,configured,sites,checked,ok).unwrap(),step);
        let mask=if i<256 {i} else {r as u32};
        let slots=k::eo_bind(mask).unwrap();
        same!((slots.mapped,slots.window,slots.ranked),(mask&1,mask>>1&1,mask>>2&1));
        same!(slots.projected,match mask&40 {8=>1,40=>2,_=>0});
        same!(slots.paging,match mask&80 {16=>1,80=>2,_=>0});
        let scheme=if r&1==0 {"http"} else {"https"};
        let host=["","a","a:","[::1]:","a:80","x@y:","a:9","127.0.0.1:"][i as usize%8];
        let control=["","\t","\r","\n","\r\n","\t\t","\t\r","\n\t"][i as usize/8%8];
        let url=format!("{scheme}://{host}{control}/site{i}.example/a?b=1#c");
        let mut corrected=vec![0;url.len()];
        let len=k::eo_authority(url.as_bytes(),&mut corrected).unwrap() as usize;
        let changed=if len==0{&url}else{std::str::from_utf8(&corrected[..len]).unwrap()};
        assert_eq!(exact_core_fetch::normalized_request_url(changed),exact_core_fetch::normalized_request_url(&url),"url {url:?} => {changed:?}");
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
        // Offered width and font size travel as raw f32 bit patterns.
        let float_bits=|n:u32,other:u32|match n%16 {
            0=>0,1=>0x80000000,2=>0x7f800000,3=>0xff800000,4=>0x7fc01234,5=>1,6=>0x80000001,_=>other
        };
        let raw=float_bits(i,r as u32);
        let font=float_bits(i+3,(r>>32) as u32);
        let offer=i/16%3;
        let width=match offer {1=>0,2=>f32::INFINITY.to_bits(),_=>raw};
        let fonts=[font];
        let sizes=if i%31==0 {&fonts[..0]} else {&fonts[..]};
        let expected_font=sizes.first().copied().unwrap_or(16f32.to_bits());
        same!(k::eo_measure(sizes,offer,raw).unwrap(),u64::from(width)<<32|u64::from(expected_font));
        let f=match i%32 {0=>-0.,1=>f64::NAN,2=>f64::INFINITY,3=>9_007_199_254_740_991.,4=>9_007_199_254_740_992.,5=>f64::NEG_INFINITY,6=>f64::from_bits(1),7=>0.,8=>-f64::from_bits(1),_=>f64::from_bits(r)};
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
        let hash=bytes.iter().fold(r,|h,b|(h^u64::from(*b)).wrapping_mul(1099511628211));
        same!(k::eo_hash(r,&bytes).unwrap(),hash);
        let fresh_plan=fresh(i,r);
        for spec in [&fresh_plan,&plans[(r as usize)%plans.len()]] {
        let name=format!("{}-{i}",["","\r\n","例","👩‍💻","\0","key","{[<>]}","\u{1f}"][i as usize%8]);
        let mut s=spec.metadata.clone();
        s.extend((u32::try_from(name.len()).unwrap()).to_le_bytes());s.extend(name.as_bytes());s.extend(&spec.tail);
        let shape=digest_id(std::iter::once(name.as_str()).chain(spec.parts.iter().map(String::as_str))).unwrap();
        let offsets=k::eo_slots(word(&s,4),word(&s,8),word(&s,12),word(&s,16),word(&s,20)).unwrap();
        same!(offsets.primary,spec.want[5]-1);
        same!(offsets.second,spec.want[6].wrapping_sub(1));
        same!(offsets.projected,if word(&s,20)==u32::MAX {u32::MAX}else{spec.want[8]-1});
        let field=match i%4 {0=>0,1=>spec.want[5],2=>spec.want[6],_=>i};
        same!(k::eo_key_error(field,offsets).unwrap(),field!=0 && spec.want[5..7].contains(&field));
        same!(k::eo_shape_id(&s).unwrap(),shape);
        same!(k::eo_layout(&s).unwrap(),spec.want.len() as u64);
        same!(k::eo_position(&s).unwrap(),if s[0]&4!=0{spec.want[3]}else{0});
        let app=std::str::from_utf8(&bytes);
        let mut want=spec.want.clone();
        let mut got=vec![0;want.len()];
        let n=if let Ok(a)=app {want[0]=collection_id(a,&name).unwrap();want[1]=shape;u32::try_from(want.len()).unwrap()}
              else {if std::ptr::eq(spec,&fresh_plan) {invalid+=1} want.fill(0);0};
        same!(k::eo_descriptor(&s,&bytes,&mut got).unwrap(),n);
        same!(&got,&want);
        if n!=0 {want[1]=i}
        got.fill(0);
        same!(k::eo_catalog(&s,&bytes,i,&mut got).unwrap(),n);
        same!(&got,&want);
        }
        count+=1;
    }
    println!("{SEED} {count} {invalid} {row_errors} {}",plans.len());
}
