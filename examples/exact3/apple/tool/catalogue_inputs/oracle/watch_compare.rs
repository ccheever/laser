// Differential against Snapshot.files' exact key and ordering type.
use std::collections::BTreeMap;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::ffi::OsStr;
mod k {include!(concat!(env!("W"),"/abi/catalogue.rs"));}

fn main() {
    let mut table=[k::AtWatchedInput::default();2];
    let mut pair=[k::AtCiWatchRow::default();2];
    pair[0].stop=1;
    let mut storage=*b"b!";
    let mut words=[123;16];
    for (ticket, key, width) in [(0,b"a",12),(-2,b"a",12),(-1,b"b",16),(-3,b"x",0),(-1,b"a",13)] {
        let before=(pair,storage,words,table);
        assert_eq!(k::at_catalogue_watch(ticket,key,&[0;16][..width],&mut storage,&mut words,&mut pair,&mut table).unwrap(),0);
        assert_eq!(before,(pair,storage,words,table));
    }
    let mut oracle=BTreeMap::<PathBuf,Vec<u64>>::new();
    let (mut names,mut words,mut rows)=(Vec::new(),Vec::new(),Vec::new());
    let mut files=Vec::new();
    let mut raw=Vec::new();
    for prefix in ["", ".", "..", "/", "./", "../", "a/", "a/./", "a//", "a/../", "a", "/a", "/a//", "//", "!", ".x", "..x"] {
        for part in ["", "/", "x", "xx", "/.", "/..", "!", "0", "/a/b", "///a//b", "a/", "é"] {
            raw.push(format!("{prefix}{part}").into_bytes());
        }
    }
    let mut seed=771729u32;
    for i in 0..4096 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut p=format!("{:03}/./x/{}",seed%582,i%111).into_bytes();
        p.push((seed>>24) as u8);
        raw.push(p);
    }
    for (i,key) in raw.iter().enumerate() {
        let path=Path::new(OsStr::from_bytes(key));
        let ticket=k::at_catalogue_lookup(key,&names,&rows,&files).unwrap();
        assert_eq!(ticket>0,oracle.contains_key(path),"{path:?}");
        if ticket>0 { continue; }
        let obs=vec![i as u64;[0,12,16][i%3]];
        oracle.insert(path.to_path_buf(),obs.clone());
        names.resize(names.len()+key.len(),0);
        words.resize(words.len()+obs.len(),0);
        rows.push(Default::default());
        files.push(Default::default());
        assert_eq!(k::at_catalogue_watch(ticket,key,&obs,&mut names,&mut words,&mut rows,&mut files).unwrap(),1);
    }
    let mut visible=0;
    for (i,(path,obs)) in oracle.iter().enumerate(){
        let r=rows[i];
        assert_eq!(&names[r.start as usize..r.stop as usize],path.as_os_str().as_bytes());
        let entry=files[r.slot as usize];
        assert_eq!(entry.path,r.slot);
        assert_eq!(entry.state==u32::MAX,obs.is_empty());
        if !obs.is_empty(){assert_eq!(&words[entry.state as usize..][..r.width as usize],obs);}
        if !obs.is_empty(){
            visible=k::at_catalogue_watch_next(&rows,&files,visible,true).unwrap();
            assert_eq!(visible as usize,i+1);
        }
    }
    assert_eq!(k::at_catalogue_watch_next(&rows,&files,visible,true).unwrap(),0);
    let positions:BTreeMap<_,_>=oracle.keys().enumerate().map(|(i,p)|(p.as_path(),i as i64+1)).collect();
    let mut checked=0;
    for i in 0..1_000_000 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut key=raw[seed as usize%raw.len()].clone();
        match i%5 {
            0=>key.extend_from_slice(b"//."),
            1=>key.extend_from_slice(b"/../missing"),
            2=>key.truncate((seed>>16) as usize%(key.len()+1)),
            3=>key.extend_from_slice(&seed.to_le_bytes()),
            _=>(),
        }
        let p=Path::new(OsStr::from_bytes(&key));
        let got=k::at_catalogue_lookup(&key,&names,&rows,&files).unwrap();
        let want=positions.get(p).copied().unwrap_or(0);
        assert_eq!(got.max(0),want,"lookup {p:?}");
        checked+=1;
    }
    println!("{checked}");
}
