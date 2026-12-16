use crate::rng;
pub fn exercise() -> usize {
    let mut n = 0;
    for (count,size) in [
        (2000,Size::default()),
        (500,Size {states:8,derives:6,actions:6,depth:4,events:30,..Size::default()}),
        (108,Size {schedule:false,..Size::default()}),
        (108,Size {stale_reads:true,..Size::default()}),
        (108,Size {schedule:false,stale_reads:true,..Size::default()})] {
        for seed in (0..count).chain([12345,u64::MAX]) {
            for calls in [true,false] {
                let mut g=Gen::new(seed,&size);
                g.calls=calls;
                let expected=(g.program(),g.events(),g.called);
                assert_eq!(crate::candidate::run(seed,&size,calls),expected,"{seed} {size:?} {calls}");
                n+=1;
            }
        }
    }
    n
}
pub fn scan() -> usize {
    let mut total=0;
    let mut r=Rng::new(72);
    for i in 0..1_000_000 {
        let mut s=String::new();
        for _ in 0..r.below(12) {
            s.push_str(r.pick(&["."," = ","\r\n","\n","\r","\t","_","let"," ","a9","Zs","\u{2004}","0","\0","Ω","⛵","A","9Y","a.b","..","(a)", "s1 = ", "let = ", "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"]));
            if r.chance(1,8) { s.push(char::from_u32(r.below(256) as u32).unwrap()); }
        }
        reads::check(&s);
        total+=1;
        let bytes=[(i%256) as u8,r.below(256) as u8,r.below(256) as u8];
        if std::str::from_utf8(&bytes).is_err() {
            assert_eq!(crate::dt_ffi::dt_gen_names(&bytes,&mut [0;3]).unwrap(),u32::MAX,"{bytes:?}");
        }
    }
    total
}
pub fn examples() {
    for s in ["A", "", "a = 1", "x = b", "let = 1", "leT = three", "aa9b.b", ".a ab", "a9 x.aa.β9_z\r\n",
              "9A B", "Z_9 _8 _ 9 a", "let x = _9", "a = x\nx = a", "a = b.c + d.e", "a = a = z",
              "A@B[C]D^_\u{60}a{z}9a0z/0:9", "\u{2002}y = a\n\t z = y", "a = x.y\n  a.a = c()\r\n\n",
              "💙.dot 0m 9M a_9 foo.foo a a aa", "X = ", "A = Z", "X = y + x / y", "v = no_underscores9"] {
        reads::check(s);
        let mut row=format!("N x{}",crate::hex(s));
        for w in reads::original(s) {row.push(' '); row.push_str(&crate::hex(&w));}
        println!("{row}");
    }
}

// Oracle only. Check the full visible order even where the generator itself
// observes only membership. The production adapter never decodes these rows.
fn unpack(mut bytes:&[u8])->Vec<&[u8]> {
    let mut result=Vec::new();
    while !bytes.is_empty(){
        let n=u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
        result.push(&bytes[4..4+n]);
        bytes=&bytes[4+n..];
    }
    result
}
fn strings(bytes:&[u8])->Vec<&str>{
    unpack(bytes).into_iter().map(|b|std::str::from_utf8(b).unwrap()).collect()
}
fn table(bytes:&[u8])->std::collections::BTreeMap<&str,Vec<&str>> {
    let rows=unpack(bytes);
    let mut result=std::collections::BTreeMap::new();
    for pair in rows.chunks(2) {
        let key=std::str::from_utf8(pair[0]).unwrap();
        assert_eq!(result.insert(key,strings(pair[1])), None);
    }
    result
}
pub fn sequences()->usize{
    let mut rng=Rng::new(73);
    let words=["a","b","_c","a9","d","", "y","x","longlonglonglonglonglonglonglong","β","💙","x\0a"];
    let terms=[" ", " .", " = b\n", "a","b","_c","x","y",".field","(b)", "a9", "\u{2004}", "let a = ","💙","\0", "9"];
    for i in 0..1_000_000 {
        let bypass=i%13==12;
        let size=Size{stale_reads:bypass,..Size::default()};
        let size_k=crate::candidate::Size{stale_reads:bypass,..Default::default()};
        let mut g=Gen::new(1,&size);
        let mut k=crate::candidate::Gen::new(1,&size_k);
        let mut text=String::from("a ");
        for _ in 0..rng.below(12){text.push_str(rng.pick(&terms));}
        let slot=if i==0 {"a"} else {*rng.pick(&words)};
        let other=*rng.pick(&words);
        let key=*rng.pick(&words);
        for (name,expr) in [("x",text.as_str()),("y","x.b + x + b"),(key,"x + y + d")] {
            g.note_reads(name,expr);
            k.note_reads(name,expr);
        }
        let map=table(&k.reads);
        assert_eq!(map.len(),g.reads.len(),"sequence {i}, {text:?}, {key:?}");
        for (n,v) in &g.reads {assert_eq!(map.get(n.as_str()).unwrap(),v,"{i} {text:?} {key:?} {n}");}
        g.wrote(slot);
        k.wrote(slot);
        assert_eq!(strings(&k.written),g.written,"{i} {slot:?}");
        let mut left=Vec::new();
        let mut left_k=Vec::new();
        std::mem::swap(&mut left,&mut g.written);
        std::mem::swap(&mut left_k,&mut k.written);
        for x in [other,other] { g.wrote(x); k.wrote(x); }
        g.join_written(left);
        k.join_written(left_k);
        assert_eq!(strings(&k.written),g.written,"{i} {slot:?} {other:?}");
        let pad=*rng.pick(&["", " ", "\t\t","💙\n"]);
        for name in [slot,"y",other,key,"x","d"] {
            assert_eq!(k.stale(name),g.stale(name),"{i} {text:?} {key:?} {name:?} {slot:?} {other:?}");
            let path=format!("{name}{}",rng.pick(&["",".",".a.💙","..","._name123456789012345"]));
            assert_eq!(k.readable(&path),g.readable(&path),"{i} {text:?} {key:?} {path:?} {slot:?} {other:?}");
        }
        assert_eq!(strings(&k.snapshots),g.snapshots,"{i} {text:?}");
        assert_eq!(k.snapshot_lets(pad),g.snapshot_lets(pad),"{i} {text:?} {pad:?}");
        assert_eq!(k.snapshot_lets(pad),g.snapshot_lets(pad),"{i} second drain");
        assert_eq!(strings(&k.snapshots),g.snapshots);
    }
    1_000_000
}

fn packed(words:&[String])->Vec<u8> {
    let mut bytes=Vec::new();
    for s in words {bytes.extend((s.len() as u32).to_le_bytes()); bytes.extend(s.as_bytes());}
    bytes
}
pub fn vectors(){
    for (text,slot,arm,key,path,pad,bypass) in [
        ("a.a + b + a","a","b","z","y.field.next","  ",false),
        ("a = z\nlet a = b.c","c","c","q","x.field","",false),
        ("a","a","a","x","x","",false),
        ("a","a","b","x","x.β","",true),
        ("_a9","_a9","d","y","y.","\t",false),
        ("","💙","a","a","💙.β","💙",false),
        ("","v","","","..","",false),
        ("a + z","a","b","a","y.longlonglonglonglonglonglonglong","  ",false),
        ("z","p","q","z","a.b","",false),
        ("a = b.c","a","p","z","x"," ",false),
        ("let q = a\r\n z","z","b","z","y","",false),
        ("x.y + q.q","d","d","d","x.y","",false)] {
        let size=Size{stale_reads:bypass,..Size::default()};
        let mut g=Gen::new(1,&size);
        for (n,t) in [("x",text),("y","x.b + x + b"),(key,"x + y + d")] { g.note_reads(n,t); }
        g.wrote(arm);
        let branch=std::mem::take(&mut g.written);
        g.wrote(slot);
        g.wrote(slot);
        g.join_written(branch);
        let stale=g.stale(path.split('.').next().unwrap());
        let shown=g.readable(path);
        g.readable(path);
        let extra=g.readable(arm);
        let saved=packed(&g.snapshots);
        let bindings=g.snapshot_lets(pad);
        print!("R {} {}",bypass as u8,stale as u8);
        for s in [text,slot,arm,key,path,pad,&shown,&extra,&bindings] {print!(" x{}",crate::hex(s));}
        for bytes in [packed(&g.written),saved,packed(&g.reads[key])] {
            print!(" x");
            for b in bytes { print!("{b:02x}"); }
        }
        println!();
    }
}

pub fn nav_samples() { nav::vectors(); }
pub fn nav_comparison() -> usize {
    let size=Size::default();
    let size_k=crate::candidate::Size::default();
    let env=Env::default();
    let env_k=crate::candidate::Env::default();
    let mut cases=0;
    for seed in 0..1_000_000 {
        let mut g=Gen::new(seed,&size);
        let mut k=crate::candidate::Gen::new(seed,&size_k);
        if seed%2==0 {g.wrote("nav");k.wrote("nav");}
        let pad=[""," ", "    ","\t", "λ"][seed as usize%5];
        let expected=g.nav_stmt(&env,pad);
        let actual=k.nav_stmt(&env_k,pad);
        assert_eq!((actual,*rng::state(&mut k.rng)),(expected,*rng::state(&mut g.rng)),"nav seed {seed}");
        assert_eq!(strings(&k.snapshots),g.snapshots,"nav snapshots {seed}");
        nav::clear_trace();
        cases+=1;
    }
    cases
}

// These are the observable results at the generator boundary. Several
// entries mutate a table or drive a request loop instead of returning text.
fn output(name:&str, seed:u64, restore:bool) -> String {
    let size=Size::default();
    let other=crate::candidate::Size::default();
    let mut g=Gen::new(seed,&size);
    let mut k=crate::candidate::Gen::new(seed,&other);
    let (observed,expected)=match name {
        "names" => (format!("{:?}",reads::adapted("a + b")),format!("{:?}",reads::original("a + b"))),
        "wrote" | "join" => {
            if name=="join" {
                k.join_written(packed(&["a".into()]));
                g.join_written(vec!["a".into()]);
            } else {
                k.wrote("a");
                g.wrote("a");
            }
            (format!("{:?}",strings(&k.written)),format!("{:?}",g.written))
        }
        "note" => {
            k.note_reads("x","a + b");
            g.note_reads("x","a + b");
            (format!("{:?}",table(&k.reads)),format!("{:?}",g.reads))
        }
        "stale" | "readable" | "lets" => {
            k.wrote("a");
            g.wrote("a");
            if name=="stale" {
                (k.stale("a").to_string(),g.stale("a").to_string())
            } else {
                let found=k.readable("a.b");
                let wanted=g.readable("a.b");
                if name=="readable" {(found,wanted)}
                else {(k.snapshot_lets(" "),g.snapshot_lets(" "))}
            }
        }
        "nav_table" => (crate::candidate::route_table(),nav::TABLE.to_owned()),
        "nav_derive" => {
            let (mut text,mut stock)=(String::new(),String::new());
            k.nav_derives(&mut text);
            g.nav_derives(&mut stock);
            (text,stock)
        }
        "nav_render" | "nav_step" => {
            let text=k.nav_stmt(&crate::candidate::Env::default()," ");
            let stock=g.nav_stmt(&Env::default()," ");
            (text,stock)
        }
        "choice" => {
            // The stock navigation arm records its weighted choice before
            // evaluating any expressions used for the chosen verb.
            g.nav_stmt(&Env::default()," ");
            let expected=crate::TABLE.with_borrow(|(_,rows)| {
                rows.iter().find_map(|(&(kind,_,answer),&(before,_))|
                    (kind==7 && before==seed).then_some(answer)).unwrap()
            });
            let actual=crate::dt_ffi::dt_gen_choice(rng::state(&mut k.rng),7,0).unwrap();
            (actual.to_string(),expected.to_string())
        }
        _=>unreachable!()
    };
    if restore {expected} else {observed}
}

pub fn substitution(name:&str) {
    for seed in 0..64 {
        crate::TABLE.with_borrow_mut(|(_,rows)|rows.clear());
        crate::CLEAN.set(true);
        let reference=output(name,seed,true);
        let clean=output(name,seed,false);
        assert_eq!(clean,reference);
        crate::CLEAN.set(false);
        let altered=output(name,seed,false);
        if altered!=reference {
            let substituted=output(name,seed,true);
            assert_eq!(substituted,reference);
            println!("detected {name}");
            return
        }
    }
    panic!("no distinguishing input for {name}");
}
