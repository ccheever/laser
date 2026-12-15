pub(super) fn cases() {
    query_vectors();
    use super::super::{case, example, values::Pointer, write::Encoder, Fixture, RunFile};
    use crate::space::literal;
    let mut store = example();
    let p = store.parts.as_mut().unwrap();
    let mut host = Fixture::new();
    let mut file = super::super::super::run_header(0, 123, false);
    file.resize(4096, 0);
    let mut listed = vec![];
    for (i, seq) in ["ddpvvdddpd", "ppp", "dddd", "vvv", "dppdd", "vvdddvvdd"]
        .iter()
        .enumerate()
    {
        let mut writer = Encoder::new(p.wide.clone());
        case("walkwriter", i);
        println!("\tvar s: FixedArray[u64,8]=fixed_new()");
        for (j, c) in seq.bytes().enumerate() {
            let key = vec![(i * 16 + j + 1) as u8; 1 + (7 * j) % 6];
            let pointer = c == b'p';
            let f = 65 + j as u32 % 2;
            let len = 1024 + 17 * j as u32;
            let value = match c {
                b'd' => None,
                b'p' => Some(
                    Pointer {
                        file: f,
                        offset: UNIT,
                        length: len,
                        checksum: 123,
                    }
                    .encode(),
                ),
                _ => Some(vec![0; 7]),
            };
            writer.push(&key, value.as_deref(), None, pointer).unwrap();
            println!("\tif sw_writer_row(edit s: s.as_mut_slice(), key: {}, deleted: {}, pointer: {pointer}, file: {f}, length: {len})!={}: return false",key.len(),value.is_none(),j==0);
        }
        let (bytes, mut part, _) = writer.finish(1).unwrap();
        part.file = 9;
        part.offset = file.len() as u64;
        file.extend(bytes);
        let max_key = (0..seq.len()).map(|j| 1 + (7 * j) % 6).max().unwrap();
        println!("\treturn s[0]=={} and s[1]=={} and s[2]=={} and s[3]=={} and s[4]=={} and s[5]=={} and s[6]=={} and s[7]=={max_key}",part.rows,part.deletes,part.stretch,part.leading_deletes,part.trailing_deletes,part.values,part.named);
        listed.push(part);
    }
    p.files
        .insert(9, RunFile::stated(9, 123, file.len() as u64, 0));
    host.bytes.borrow_mut().insert(9, file);
    let unbounded = (Bound::Unbounded, Bound::Unbounded);
    let listed = Rc::new(listed);
    fill_vectors(&listed,p,&mut host);
    let mut i = 0;
    for reverse in [false, true] {
        let mut chain = Chain::new(listed.clone(), unbounded, reverse, true, 0);
        let mut taken = 0;
        loop {
            let at = chain.next_part(p, &mut host, unbounded).unwrap();
            let id = at.as_ref().map_or(u32::MAX, |q| {
                listed.iter().position(|v| v == q).unwrap() as u32
            });
            case("walkpart", i);
            i += 1;
            println!(
                "\treturn sw_walk_part(count: {}, taken: {taken}, reverse: {reverse})=={id}",
                listed.len()
            );
            if at.is_none() {
                break;
            }
            taken += 1;
        }
    }
    for (i, (stretch, deletes)) in [(0, 0), (1, 100), (30, 14), (u64::MAX, u64::MAX)]
        .into_iter()
        .enumerate()
    {
        let sums = Sums {
            stretch,
            deletes,
            ..Default::default()
        };
        let r = Run::new(
            Ref {
                file: 9,
                offset: 4096,
                checksum: 0,
            },
            sums,
            None,
        );
        case("walkrun", i);
        println!(
            "\treturn sw_walk_adjacent(stretch: {stretch}, deletes: {deletes})=={}",
            r.adjacent.get()
        );
    }
    let mut i = 0;
    for reverse in [false, true] {
        for key in [0u8, 1, 3, 7, 10, 11, 255] {
            let k = [key];
            for (bound, b) in [
                Bound::Unbounded,
                Bound::Included(&k[..]),
                Bound::Excluded(&k[..]),
            ]
            .into_iter()
            .enumerate()
            {
                let bounds = if reverse {
                    (b, Bound::Unbounded)
                } else {
                    (Bound::Unbounded, b)
                };
                let mut c = Chain::new(Rc::new(vec![listed[0].clone()]), bounds, reverse, true, 0);
                c.fill(p, &mut host, bounds).unwrap();
                let edge = if reverse {
                    &listed[0].last
                } else {
                    &listed[0].first
                };
                case("walkedge", i);
                i += 1;
                println!("\tif sw_walk_outside(edge: {}, key: {}, bound: {bound}, reverse: {reverse})!={}: return false",literal(edge),literal(&k),c.ended);
                while c.entry().is_some() {
                    let left = c.range_left;
                    c.advance_range();
                    println!(
                        "\tif sw_walk_advance(left: {left})!={}: return false",
                        c.range_left
                    );
                    c.fill(p, &mut host, bounds).unwrap();
                }
                println!("\treturn true");
            }
        }
    }
    let mut i = 0;
    for reverse in [false, true] {
        for x in [0u8, 2, 3, 4, 5, 6] {
            let key = &[x][..];
            for (mode, bounds) in [
                (Bound::Unbounded, Bound::Unbounded),
                (Bound::Included(&[2][..]), Bound::Included(&[5][..])),
                (Bound::Excluded(&[2][..]), Bound::Excluded(&[5][..])),
            ]
            .into_iter()
            .enumerate()
            {
                case("walkentry", i);
                i += 1;
                let op = if bounds.contains(&key) {
                    1
                } else if reverse != below(bounds.0, key) {
                    2
                } else {
                    0
                };
                println!("\treturn sw_walk_entry(key: {}, lo: b\"\\x02\", hi: b\"\\x05\", lower: {mode}, upper: {mode}, reverse: {reverse})=={op}",literal(key));
            }
        }
    }
    let mut i = 0;
    for bounded in [false, true] {
        for opened in [false, true] {
            for length in [100u64, 524288, 524289] {
                for room in [0, 4151, 4152, 4215, 4216, 524288] {
                    let header = if i % 2 == 0 { 0 } else { 64 };
                    p.call_from = 0;
                    p.read.set(524288 - room);
                    let op = if bounded
                        && !opened
                        && !p.admits_read(Image::open_read_bound() + header)
                    {
                        0
                    } else if bounded && length > super::super::budget::READ_BYTES {
                        2
                    } else {
                        1
                    };
                    case("walkopen", i);
                    i += 1;
                    println!("\treturn sw_walk_open(bounded: {bounded}, opened: {opened}, length: {length}, room: {room}, header: {header})=={op}");
                }
            }
        }
    }
}

fn fill_vectors(listed:&Rc<Vec<Part>>, p:&mut Parts, host:&mut super::super::Fixture) {
    use super::super::{case,example,write::Encoder,RunFile,Fixture};
    use crate::space::literal;
    let bounds=(Bound::Unbounded,Bound::Unbounded);
    for i in 0..listed.len()*4 {
        let part=&listed[i/4];
        let cached=i&1!=0;
        let reverse=i&2!=0;
        let mut c=Chain::new(Rc::new(vec![part.clone()]),bounds,reverse,cached,0);
        let mut data=vec![];
        loop{
            c.fill(p,host,bounds).unwrap();
            let Some((key,_))=c.entry() else{break};
            data.extend([key[0],c.range_left as u8,c.pointer() as u8]);
            if cached{c.advance_range()}else{c.advance()}
        }
        let Source::Listed(_,next)=c.source else{unreachable!()};
        case("fillblock",i);
        println!("\treturn sw_test_fill_block(count: {}, pointers: {}, reverse: {reverse}, cached: {cached}, trace: {}, ended: {}, next: {next})",part.rows,part.values!=0,literal(&data),c.ended);
    }
    for i in 0..48 {
        let mut store=example();
        let p=store.parts.as_mut().unwrap();
        let mut host=Fixture::new();
        let mut data=super::super::super::run_header(0,123,false);
        data.resize(4096,0);
        let size=[5,6000,524289,750000][i/12];
        let mut w=Encoder::new(p.wide.clone());
        w.push(b"a",Some(&vec![1;size]),None,false).unwrap();
        let (bytes,mut part,_)=w.finish(1).unwrap();
        part.file=9;
        part.offset=4096;
        data.extend(bytes);
        p.files.insert(9,RunFile::stated(9,123,data.len() as u64,0));
        host.bytes.borrow_mut().insert(9,data);
        let room=[0,4151,4152,4215,4216,5000,6050,6300,10000,65536,524287,524288][i%12];
        let mut chain=Chain::whole(vec![part.clone()],0);
        p.read.set(524288-room);
        case("filljob",i);
        println!("\tvar loan: FixedArray[u64,3]=fixed_new()");
        for _ in 0..5{
            let before=p.read.get();
            let room=p.read_room();
            let header=p.header_read(9);
            let held=chain.open.is_some();
            let opened=p.opened.borrow().contains_key(&(part.file,part.offset));
            let have=chain.resident.len();
            let ready=chain.fill_job(p,&mut host,bounds).unwrap();
            let Source::Listed(_,next)=&chain.source else{unreachable!()};
            let charged=p.read.get()-before;
            let position=chain.positioned;
            println!("\tif not sw_test_fill_job(edit loan: loan.as_mut_slice(), length: {}, room: {room}, header: {header}, held: {held}, opened: {opened}, have: {have}, charged: {charged}, limit: {}, next: {next}, ready: {ready}, stalled: {}, positioned: {position}, present: {}): return false",part.length,chain.resident.len(),p.read_stalled.get(),chain.entry().is_some());
            if ready{break}
            p.start_reading();
        }
        assert!(chain.entry().is_some());
        println!("\treturn true");
    }
    for (i,part) in listed.iter().enumerate(){
        for j in 0..4{
            p.start_reading();
            if j%2==0{p.read.set(p.read.get()+524288);}
            let mut rows=RowsOfPart::new(part,4096);
            let lo=if j<2{Bound::Unbounded}else{Bound::Excluded(part.first.as_slice())};
            let first=rows.read(p,host,lo).unwrap();
            let paused=first.is_none();
            let held=rows.rows.len();
            p.start_reading();
            let complete=first.unwrap_or_else(||rows.read(p,host,lo).unwrap().unwrap());
            case("fillrows",i*4+j);
            println!("\treturn sw_test_fill_rows(total: {}, pause: {paused}, held: {held}, left: {}, capacity: {})",complete.len(),rows.rows.len(),complete.capacity());
        }
    }
}
include!("query_vectors.rs");
include!("range_vectors.rs");
