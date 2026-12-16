// Compose independent fields as well as mutating the stored Rust fixtures.
// Bias toward valid inputs. Every tag and control byte also gets a turn.
fn put_str(b:&mut Vec<u8>,s:&[u8]){
    b.extend((s.len() as u16).to_le_bytes()); b.extend(s)
}
fn grammar(){
    let mut seed=0x73aa1001;
    let mut t=vec![0;5+4096*29];
    let mut dst=vec![0;65536];
    let mut b=Vec::new();
    let mut ok=[0usize;4];
    let long=vec![b'z';65535];
    for i in 0..1000000 {
        let random=sample(&mut seed);
        let tag=(i/8) as u8;
        let ch=[tag];
        let text:&[u8]=match i%65536 {
            0=>&long,1=>&long[..16384],2=>&long[..1024],
            _=>match random%6 {0=>&ch,1=>b"",2=>b"\0\r\n",3=>b"\xff",4=>"π🦀".as_bytes(),_=>b"123"}
        };
        b.clear();
        b.extend(b"PRJ1");
        b.extend([1,1+(random as u8&1),1+((random>>1) as u8&1)]);
        b.extend((random as u64).to_le_bytes());
        b.extend((i as u64).to_le_bytes());
        b.extend(1u16.to_le_bytes());
        b.extend((random as u64).to_le_bytes());
        b.push(if i%8==0 {tag}else{(random%18) as u8});
        b.extend((i as u32).to_le_bytes());
        let flags=(random as u32>>12)&8191;
        b.extend(flags.to_le_bytes());
        for j in 0..13 {
            if flags&(1<<j)==0 {continue}
            match j {
                3=>b.extend((random as u64).to_le_bytes()),
                4=>b.push(tag),
                7=>b.extend((i as u16).to_le_bytes()),
                8=>for _ in 0..3 {b.extend((sample(&mut seed) as u64).to_le_bytes())},
                9=>{put_str(&mut b,text); put_str(&mut b,b"slot");}
                10=>b.extend([tag;7]),
                11=>{b.extend((random as u16).to_le_bytes());put_str(&mut b,text)}
                12 if flags&2048!=0=>(),
                _=>put_str(&mut b,text)
            }
        }
        ok[0]+=projection::check(&b,&mut t) as usize;
        for diagram in [false,true] {
            b.clear();
            if diagram {b.extend(b"DGL1")} else {b.extend(b"SDV1")}
            b.extend(10f32.to_le_bytes()); b.extend(20f32.to_le_bytes());
            if !diagram {b.extend(6u32.to_le_bytes()); b.extend([0;6])}
            let limit=if diagram {256}else{512};
            let n=if i%8192<3 {limit-1+i%8192}else{random%4};
            b.extend((n as u16).to_le_bytes());
            for j in 0..n {
                for f in [j as f32,-0.,if i%7==0 {f32::from_bits(random as u32)} else {1.},0.] {b.extend(f.to_le_bytes());}
                if !diagram {b.extend(13f32.to_le_bytes());b.push(tag)}
                put_str(&mut b,if j==0 {text}else{b"q"})
            }
            if diagram {
                let wire=&[0;6];
                ok[2]+=verify(lower_diagram_leaf(wire,Some(&b)),k::sh_diagram(wire,&b,true,&mut dst).unwrap(),&dst,&b) as usize;
            } else {
                let r=decode_sdv1(&b);
                let rc=k::sh_sdv_decode(&b,&mut t).unwrap();
                assert_eq!(rc,r.as_ref().err().map_or(0,|e|e.clone() as u32+1),"{b:?}");
                if let Ok(s)=r {
                    let n=t[3] as usize;
                    let a=k::sh_sdv_encode(t[0] as _,t[1] as _,bridge::span(&b,t[2]),&b,&t[4..4+7*n],&mut dst).unwrap();
                    ok[1]+=verify(encode_sdv1(&s),a,&dst,&b) as usize;
                }
            }
        }
        b.clear();
        let depth=if i%8192==0 {33}else{random%4};
        b.resize(depth,5);
        b.push(if i%8==0 {tag}else{1+(i%3) as u8});
        put_str(&mut b,text);
        for _ in 0..depth { b.extend([2,1,0,b'2']); }
        let bold=random&1!=0;
        ok[3]+=verify(lower_math_leaf(&b,18.,bold),k::sh_math(&b,18.,bold,&mut dst).unwrap(),&dst,&b) as usize;
    }
    println!("composed PRJ1 SDV1 DGL1 math 1000000 each seed 0x73aa1001 accepted {ok:?}");
}

// Keep one scratch file per observed length. This avoids repeated
// truncation on APFS. Each case still writes the entire image and
// reopens it through the stock path-based reader.
fn ledgers(){
    use exact_core::sub_arena::PoisonLedger;
    use std::io::{Write,Seek};
    let mut files=std::collections::BTreeMap::new();
    let mut seed=0x10011002;
    let mut t=[0;4096];
    let mut b=Vec::new();
    let mut nonempty=0;
    for i in 0..1000000 {
        let n=match i%4096 {0=>0,1=>1023,2=>1024,3=>1025,_=>3};
        b.clear();
        b.extend(b"X3QP\x01"); b.extend((n as u32).to_le_bytes());
        for _ in 0..n {
            b.extend((sample(&mut seed) as u64).to_le_bytes());
            b.extend((sample(&mut seed) as u64).to_le_bytes());
            b.push(sample(&mut seed) as u8); b.push(i as u8);
        }
        match i%16 {
            4=>b[4]=(i/16) as u8,5=>b.truncate(sample(&mut seed)%b.len()),6=>b.push(0),
            7..=10=>b[i%9]^=sample(&mut seed) as u8,_=>()
        }
        let (file,ledger)=files.entry(b.len()).or_insert_with(||{
            let path=std::env::temp_dir().join(format!("ledger-compare-{}",b.len()));
            (std::fs::File::create(&path).unwrap(),FilePoisonLedger::new(path))
        });
        file.rewind().unwrap();
        file.write_all(&b).unwrap();
        let rust=ledger.load();
        let count=k::sh_ledger_read(&b,&mut t).unwrap() as usize;
        assert_eq!(rust.len(),count,"{b:?}");
        for (((a,c),s),row) in rust.iter().zip(t.chunks_exact(4)){
            assert_eq!(row,[*a,*c,s.unblessed_attempts as _,s.quarantined as _],"{b:?}");
        }
        nonempty+=(count!=0) as usize;
    }
    for (_, (file,ledger)) in files {
        drop(file);
        std::fs::remove_file(ledger.path()).unwrap();
    }
    println!("X3QP load 1000000 seed 0x10011002 nonempty {nonempty}");
}
