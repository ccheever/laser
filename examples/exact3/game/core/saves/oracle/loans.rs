// Independent comparisons for typed adapter loans. The game tests check
// the corresponding public results through the actual integrated driver.
use super::{k, Rng};
fn names(r: &mut Rng) -> (Vec<&'static str>, Vec<k::GcSavesName>, Vec<u8>) {
    let labels = ["", "a", "ab", "b", "é", "a\0", "a\n", "😀"];
    let mut keys = vec![];
    let mut bytes = vec![];
    let mut spans = vec![];
    for _ in 0..r.pick(8) {
        let s = labels[r.pick(labels.len() as u32) as usize];
        keys.push(s);
        spans.push(k::GcSavesName { first: bytes.len() as u32, count: s.len() as u32 });
        bytes.extend(s.as_bytes());
    }
    (keys, spans, bytes)
}

pub fn compare() {
    staging();
    descriptions();
    arrange();
    let mut r = Rng(super::SEED + 2);
    let mut bound = 0;
    let mut allowed = 0;
    let mut trials = 0;
    for _ in 0..1_000_000 {
        let seed = r.0;
        let (saved, a, keys) = names(&mut r);
        let (hooks, b, labels) = names(&mut r);
        let mut slots = vec![u32::MAX; hooks.len()];
        let first = saved.iter().position(|name| !hooks.contains(name)).unwrap_or(saved.len());
        let index = k::gc_saves_bind(&a, &keys, &b, &labels, &mut slots).unwrap() as usize;
        assert_eq!(first, index, "seed={seed} {saved:?} {hooks:?}");
        if index == saved.len() {
            for (slot, key) in slots.iter().zip(&hooks) {
                let found = saved.iter().position(|s| s == key).unwrap_or(saved.len());
                assert_eq!(*slot as usize, found, "seed={seed} {saved:?} {hooks:?}");
            }
            bound += 1;
        }
        let rows: Vec<_> = (0..r.pick(8)).map(|_| k::GcSavesInitialiser {
            id: u64::from(r.pick(4)), supplied: r.pick(2),
        }).collect();
        let id = u64::from(r.pick(4));
        let current = r.next();
        let old = if r.pick(2)==0 { current } else { r.next() };
        let skip = r.pick(2)==0;
        let continued = r.pick(2)==0;
        let ok = current==old || skip || (continued && rows.iter().any(|v| v.id==id && v.supplied==0));
        assert_eq!(k::gc_saves_content_digest(old,current,id,skip,continued,&rows).unwrap(), ok, "seed={seed}");
        allowed += u32::from(ok);
        trials += 1;
    }
    for (name, count) in [("bindings", bound), ("content_digest", allowed)] {
        println!("{name} {trials} {count} {}", trials-count);
    }
}

fn arrange() {
    use exact_game_core::data::{shared_sort_by_key, Writer};
    let mut r = Rng(super::SEED + 3);
    let mut trials = 0;
    for _ in 0..1_000_000 {
        let seed = r.0;
        let n = r.pick(9) as usize;
        let columns = r.pick(n as u32 + 1);
        let mut rows = vec![];
        let mut raw = vec![];
        for i in 0..n {
            let id = match r.pick(3) { 0 => u64::MAX, 1 => r.next(), _ => 0 };
            let sealed = u32::from(i>=columns as usize && r.pick(3)==0);
            let shape = raw.len() as u32;
            let size = r.pick(9);
            raw.extend(&r.next().to_le_bytes()[..size as usize]);
            let length = r.pick(9);
            raw.extend(&r.next().to_le_bytes()[..length as usize]);
            rows.push(k::GcSavesPart { id, sealed, shape, size, value: shape+size, length, digest:r.next() });
        }
        let mut keys = vec![0; n*3];
        let mut a = vec![0; raw.len()+4*n];
        let mut b = a.clone();
        let packed = k::gc_saves_arrange(&rows,columns,&raw,&raw,&mut vec![0;n*2],
            &mut vec![0;n*2],&mut keys,&mut a,&mut b).unwrap();
        assert!(packed.ok, "seed={seed}");
        let mut shapes = Writer::new();
        let mut values = Writer::new();
        let (cols, resources) = rows.split_at_mut(columns as usize);
        shared_sort_by_key(cols, |row| row.id);
        shared_sort_by_key(resources, |row| row.id);
        for (row,key) in rows.iter().zip(keys.chunks_exact(3)) {
            assert_eq!(key,[row.id,u64::from(row.sealed),row.digest], "seed={seed}");
            if row.sealed==0 {
                shapes.bytes(&raw[row.shape as usize..row.value as usize]);
                values.bytes(&raw[row.value as usize..(row.value+row.length) as usize]);
            }
        }
        assert_eq!(&a[..packed.shapes as usize], shapes.as_bytes(), "seed={seed}");
        assert_eq!(&b[..packed.values as usize], values.as_bytes(), "seed={seed}");
        trials += 1;
    }
    println!("arrange {trials} {trials} 0");
}

use exact_game_core::{Description, data::{Data, Reader, Shape, Writer}};
use k::GcSavesDeclaration;
fn save_count(n: usize) -> u32 { u32::try_from(n).unwrap() }
include!("adapter/declaration.rs");

fn sample(r: &mut Rng) -> Shape {
    fn add(w: &mut Writer, r: &mut Rng, depth: u32) {
        let kind = r.pick(if depth==0 {12} else {17});
        w.u8(kind as u8);
        match kind {
            12..=14 => {
                if kind==13 { w.u32(r.next() as u32); }
                add(w,r,depth-1);
            }
            15 | 16 => {
                w.u64(r.next());
                let n = r.pick(4);
                w.u32(n);
                for i in 0..n {
                    w.u32(u32::MAX-i);
                    if kind==16 {
                        let fields = r.pick(3);
                        w.u32(fields);
                        for j in 0..fields {
                            w.u32(j);
                            add(w,r,depth-1);
                        }
                    } else { add(w,r,depth-1); }
                }
            }
            _ => {}
        }
    }
    let mut w=Writer::new();
    add(&mut w,r,5);
    Shape::decode(&mut Reader::new(w.as_bytes())).unwrap()
}

fn descriptions() {
    let mut r = Rng(super::SEED + 4);
    let mut trials = 0;
    for _ in 0..1_000_000 {
        let seed=r.0;
        let d=Description {
            tick_rate:r.next() as u32, chance:r.next(), arguments:sample(&mut r),
            columns:(0..r.pick(3)).map(|_| (r.next(),sample(&mut r))).collect(),
            resources:(0..r.pick(3)).map(|_| (r.next(),sample(&mut r))).collect(),
            content:(0..r.pick(4)).map(|_| r.next()).collect(),
            input_shapes:Shape::Bool,
        };
        let mut w=Writer::new();
        w.u32(d.tick_rate);
        w.u64(d.chance);
        d.content.encode(&mut w);
        d.arguments.encode(&mut w);
        for group in [&d.columns,&d.resources] {
            w.len(group.len());
            for (id,s) in group {
                w.u64(*id);
                s.encode(&mut w);
            }
        }
        assert_eq!(wire(&d),w.as_bytes(),"seed={seed}");
        trials+=1;
    }
    println!("description {trials} {trials} 0");
}

fn staging() {
    use exact_game_core::data::{Reader,Writer};
    let mut r=Rng(super::SEED+5);
    let mut counts=[0usize;4];
    for _ in 0..1_000_000 {
        let seed=r.0;
        let width=r.pick(9) as usize;
        let current=r.next().to_le_bytes();
        let setup=r.next().to_le_bytes();
        let first=&current[..width];
        let second=&setup[..if r.pick(2)==0 {0} else {width}];
        let mut dst=[0;17];
        let n=first.len()+second.len();
        let short=r.pick(5)==0;
        let size=n+usize::from(short);
        let ok=k::gc_saves_words(first,second,&mut dst[..size]).unwrap();
        assert_eq!(ok,!short,"words {seed}");
        if ok {
            assert_eq!(&dst[..n], [first,second].concat(),"words {seed}");
            counts[0]+=1;
        }

        let n=r.pick(6) as usize;
        let pause=r.pick(width as u32+1) as usize;
        let mut ticks=[0;5];
        let mut due=[0;5];
        let mut raw=[0;40];
        let mut values=[0;40];
        let mut flags=[0;5];
        let mut valid=true;
        let mut last=2;
        for i in 0..n {
            ticks[i]=if r.pick(5)==0 {r.next()%6} else {last+r.next()%3};
            valid &= ticks[i]>=last;
            last=ticks[i];
            let bytes=&mut raw[i*width..(i+1)*width];
            bytes.copy_from_slice(&r.next().to_le_bytes()[..width]);
            if pause<width {
                bytes[pause]=if r.pick(7)==0 {2} else {r.pick(2) as u8};
                valid &= Reader::new(&bytes[pause..]).bool().is_ok();
            }
        }
        let ok=k::gc_saves_queue(2,width as u32,pause as u32,&ticks[..n],&raw[..width*n],
            &mut due[..n],&mut values[..width*n],&mut flags[..n]).unwrap();
        assert_eq!(ok,valid,"queue {seed}");
        assert_eq!(due,if ok {ticks} else {[0;5]},"due {seed}");
        assert_eq!(values,if ok {raw} else {[0;40]},"rows {seed}");
        if ok {
            counts[1]+=1;
            for i in 0..n {
                assert_eq!(flags[i],if pause<width {raw[i*width+pause]} else {0},"pause {seed}");
            }
        } else {assert_eq!(flags,[0;5],"refused {seed}");}

        let kind=r.next();
        let sequence=r.pick(2)==0;
        let present=r.pick(3)!=0;
        let body=if present {first} else {&[]};
        let mut w=Writer::new();
        w.bool(present);
        if sequence && present {w.bytes(body);} else {w.raw(body);}
        let mut bytes=w.into_bytes();
        let bad=r.pick(8)==0;
        let size=bytes.len()+usize::from(bad);
        let ok=k::gc_saves_value(kind,present,sequence,body,&mut dst[..size]).unwrap();
        assert_eq!(ok,!bad,"value {seed}");
        if ok {counts[2]+=1;assert_eq!(&dst[..size],bytes,"bytes {seed}");}
        match r.pick(7) {
            0=>bytes.clear(),
            1=>bytes[0]=255,
            2=>bytes.push(1),
            3 if bytes.len()>1=>{bytes.pop();},
            _=>{}
        }
        let mut reader=Reader::new(&bytes);
        let code=match reader.bool() {
            Err(_) if bytes.is_empty()=>2,
            Err(_)=>3,
            Ok(false)=>if reader.finish().is_ok() {0} else {4},
            Ok(true) if sequence && (reader.bytes().is_err() || reader.finish().is_err())=>5,
            Ok(true)=>1,
        };
        dst.fill(99);
        assert_eq!(k::gc_saves_unpack(kind,sequence,&bytes,&mut dst[..bytes.len()]).unwrap(),code,"unpack {seed}");
        if code<2 {
            counts[3]+=1;
            assert_eq!(&dst[..bytes.len()],bytes,"claim {seed}");
        } else {assert_eq!(dst,[99;17],"failed claim {seed}");}
    }
    for (name,ok) in ["words","queue","value","unpack"].into_iter().zip(counts) {
        println!("{name} 1000000 {ok} {}",1_000_000-ok);
    }
}
