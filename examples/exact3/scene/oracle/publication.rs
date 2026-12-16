use exact_scene::{Header,Item,Node,Removal,Revision,Table,SCHEMA};
use std::collections::{BTreeMap,BTreeSet};
use std::mem::{size_of,size_of_val};
type Ids=BTreeSet<u32>;
type Refused<T>=Result<T,String>;
type Refusal=Refused<()>;
#[derive(Default)]
struct Probe { header:Header, roots:Vec<u32>, items:BTreeMap<u32,Item> }
include!(concat!(env!("TMPDIR"),"/publication-ref.rs"));
#[cfg(compare_publication)]
include!(concat!(env!("TMPDIR"),"/abi/scene.rs"));

fn key(id:u32,generation:u32)->u64 { (generation as u64)<<32 | id as u64 }
fn draw(seed:&mut u32)->u32 {
    *seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed
}
fn case(i:usize, seed:&mut u32, log:Option<&mut std::fs::File>){
    use std::io::Write;
    let mut scene=Probe::default();
    let mut r=Revision::default();
    scene.header=Header{revision:8,generation:7,session:11,roots:2,..Default::default()};
    scene.roots=vec![u32::MAX,0];
    r.children=scene.roots.clone();
    r.header=Header{schema:SCHEMA,base:8,revision:9,..scene.header};
    let names=Table::SPELLINGS;
    let last=names.split(' ').count() as u32-1;
    let mut items=Vec::new();
    let item=|n:u32,g:u32|Item{node:Node{node:n,generation:g,..Default::default()},children:vec![]};
    let mode=if i<64 {i/16} else {(i/16)%4};
    let drawing=mode==1;
    let membership=mode>=2;
    if membership {
        let ids=[u32::MAX,0,1,7,3,33,81,5,77,2,17];
        for id in ids {scene.items.insert(id,item(id,if id==0{u32::MAX}else{4}));}
        let mut remove=|n,g|r.removals.push(Removal::new(key(n,g),0));
        match i {
            32=>{},
            33=>remove(7,5),
            34=>remove(9,4),
            35=>{remove(7,4);remove(7,4);remove(1,5)},
            36=>{remove(7,4);remove(7,4);remove(1,4);remove(1,4)},
            37=>{remove(0,u32::MAX);remove(u32::MAX,4)},
            38=>items.push(item(7,3)),
            39=>items.push(item(7,4)),
            40=>items.push(item(7,5)),
            41=>{r.header.whole=1;items.push(item(7,5))},
            42..=44=>{remove(7,4);items.push(item(7,(i-39) as u32))},
            45=>items.push(item(999,u32::MAX)),
            46=>r.removals.push(Removal::new(key(7,5),1)),
            47=>{remove(u32::MAX,4);items.push(item(u32::MAX,4))},
            _=>{
                let mut shuffled=ids;
                for j in 1..ids.len(){shuffled.swap(j,draw(seed) as usize%(j+1))}
                for &id in &shuffled[..i%12] {remove(id,if id==0{u32::MAX}else{4})}
                if i%7==0 {remove(shuffled[0],4)}
                if i%5==0 {remove(draw(seed),draw(seed))}
                for &id in &shuffled[..i%5] {items.push(item(id,draw(seed)%8))}
                if i%3==0 {r.header.whole=1}
            }
        }
    }else{
        let h=&mut r.header;
        match i%16 {
            0=>{},
            1=>h.schema=u32::MAX,
            2=>scene.header.revision=0,
            3=>h.session=u64::MAX,
            4=>h.generation=0,
            5=>h.base=9,
            6=>h.revision=8,
            7=>{h.revision=7;h.whole=2},
            8=>h.whole=1,
            9=>h.tables=1,
            10=>h.roots=3,
            11=>r.children.clear(),
            12=>r.children.reverse(),
            13=>r.utf8.push(0),
            14=>{h.whole=1;r.removals.push(Removal::new(0,0))},
            _=>{scene.header.revision=u64::MAX;h.revision=u64::MAX;h.base=u64::MAX}
        }
        if matches!(i,64|80) {
            *h=Header{roots:0, ..*h};
            scene.header.roots=0;scene.roots.clear();r.children.clear();
        }else if matches!(i,65|81) {
            h.schema=SCHEMA;r.children.clear();r.utf8.resize(8,0);
        }else if matches!(i,66|82) {
            scene.header.revision=8;h.roots=0;r.children.clear();
        }else if i>=64{
            match i%9 {
                0=>h.schema=draw(seed),
                1=>{h.whole=1;scene.header.revision=0},
                2=>h.revision=draw(seed) as u64,
                3=>h.base=draw(seed) as u64,
                k=>{
                    *h=Header{schema:SCHEMA,base:8,revision:9,..scene.header};
                    for table in [0,last,[1,last,last+1,u32::MAX,0][k-4]]{
                        r.removals.push(Removal::new(key(draw(seed),draw(seed)),table));
                    }
                }
            }
        }
    }
    let old=scene.header;
    let h=r.header;
    let headers=[old.session,old.generation as u64,old.revision,old.roots as u64,
                 h.session,h.generation as u64,h.revision,h.roots as u64,h.whole as u64,
                 h.schema as u64,h.base,h.tables,r.size() as u64,size_of::<Header>() as u64];
    let removed=r.removals.iter().flat_map(|x|[x.table as u64,x.key]).collect::<Vec<_>>();
    let updates=items.iter().map(|x|key(x.node.node,x.node.generation)).collect::<Vec<_>>();
    let held=r.removals.iter().map(|x|x.key as u32).chain(items.iter().map(|x|x.node.node))
        .map(|id|scene.items.get(&id).map_or(u64::MAX,|x|x.node.generation as u64)).collect::<Vec<_>>();
    let mut mask=0;
    let mut empty=drawing;
    let mut gone=Ids::new();
    let result=if membership {
        scene.removed(&r.removals).and_then(|set|{
            gone=set;
            scene.generations(&items,&gone,h.whole!=0)
        })
    }else if drawing{scene.advance_drawing(&r)}
    else{scene.before_decode(&r,&mut mask,&mut empty)};
    if !membership && result.is_err(){assert_eq!(scene.header,old)}
    let expected=result.map(|_|if membership{gone.len() as i64}else{empty as i64});
    #[cfg(compare_publication)]
    {
        let mut msg=[0;256];
        let mut bits=[u64::MAX];
        let mut slots=[0;24];
        let code=if membership {
            ffi::scene_membership(&removed,&updates,&held,h.whole!=0,&mut slots,&mut msg)
        }else{
            ffi::scene_publication(&headers,SCHEMA,names.as_bytes(),&scene.roots,&r.children,&removed,drawing,&mut bits,&mut msg)
        }.unwrap();
        let actual=if code<0 {
            assert_ne!(code,-1);
            Err(String::from_utf8(msg[..(-code-2) as usize].to_vec()).unwrap())
        }else{Ok(code)};
        assert_eq!(expected,actual,"i={i} headers={headers:?} removed={removed:?} updates={updates:?} held={held:?}");
        if code>=0 && membership {
            assert!(gone.iter().copied().eq(slots[..code as usize].iter().map(|k|(k>>32) as u32)),"i={i}");
        }else if code>=0 {assert_eq!(bits[0],mask,"i={i}")}
    }
    if let Some(f)=log{
        let mut put=|x:u64|f.write_all(&x.to_le_bytes()).unwrap();
        put(mode as u64);put(SCHEMA as u64);
        for x in headers{put(x)}
        for xs in [&scene.roots,&r.children]{put(xs.len() as u64);for x in xs{put(*x as u64)}}
        for xs in [&removed,&updates,&held]{put(xs.len() as u64);for x in xs{put(*x)}}
        put(mask);put(gone.len() as u64);for x in gone{put(x as u64)}
        let msg=expected.as_ref().err().map_or("",String::as_str);
        put(expected.clone().unwrap_or_else(|s|-2-s.len() as i64) as u64);
        put(names.len() as u64); put(msg.len() as u64);
        f.write_all(names.as_bytes()).unwrap();f.write_all(msg.as_bytes()).unwrap();
    }
}

fn main(){
    let mut seed=0x5cae101;
    #[cfg(not(compare_publication))]
    {
        let mut f=std::fs::File::create("publication.bin").unwrap();
        for i in 0..96{case(i,&mut seed,Some(&mut f))}
    }
    #[cfg(compare_publication)]
    {
        let n=std::env::args().nth(1).map(|s|s.parse().unwrap()).unwrap_or(1_000_000);
        let mut counts=[0usize;3];
        for i in 0..4*n {
            let mode=(i/16)%4;
            let k=mode.min(2);
            if counts[k]<n {case(i,&mut seed,None);counts[k]+=1;}
        }
        println!("{} apply headers, {} drawing headers and {} membership cases matched",counts[0],counts[1],counts[2]);
    }
}
