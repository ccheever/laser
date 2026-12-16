use crate::inventory::*;
use std::collections::BTreeMap;

fn compare(input:&str, text:&[u8], rows:&[u64], map:&BTreeMap<String,usize>)->u64 {
    let pos=lo_inventory_find_input(input.as_bytes(),text,rows).unwrap();
    let expected=map.keys().take_while(|x|x.as_str()<input).count() as u64
        | (u64::from(map.contains_key(input))<<32);
    assert_eq!(pos,expected,"query={input:?} map={map:?}");
    expected
}
pub fn run(n:usize) {
    let mut random=0x5ca11ab1u32;
    let mut map=BTreeMap::new();
    let mut words=[0;66];
    let mut text=[0;8192];
    let mut totals=[0;4];
    let mut duplicate=0;
    for i in 0..n {
        if i%64==0 {map.clear();words.fill(0);}
        random=random.wrapping_mul(1664525).wrapping_add(1013904223);
        let x=random as usize;
        let key=format!("{}{}",["","é\n","a/","\0","😀","p\t","x/./",".."][x%8],x%97);
        let key=if x%7==0 {""} else {&key};
        let rank=compare(key,&text,&words,&map);
        let got=lo_inventory_insert_input(key.as_bytes(),&mut text,&mut words).unwrap();
        assert_eq!(rank,got,"insert {key:?} at {i}");
        duplicate+=usize::from(map.insert(key.into(),i).is_some());
        assert_eq!(words[0] as usize,map.len());
        compare(key,&text,&words,&map);
        totals[0]+=1;

        let mut bytes=format!("id blob {}\n",x%23).into_bytes();
        bytes.extend(std::iter::repeat_n((x>>12) as u8,x%23));
        bytes.push(10);
        match (x>>8)%10 {
            0=>bytes.truncate(x%bytes.len()),
            1=>bytes[1]=(x>>16) as u8,
            2=>bytes[3]=b't',
            3=>bytes.splice(8..9,b"18446744073709551616".iter().copied()).for_each(drop),
            4=>bytes.insert(8,b'+'),
            5=>bytes=b"id\n".to_vec(),
            6=>bytes[8]=0,
            _=>(),
        }
        let mut result=[0;2];
        let tag=lo_inventory_blob(&bytes,b"id",&mut result).unwrap();
        let reply=match tag {
            0=>Ok(result),
            1=>Err("truncated blob header".into()),
            2=>Err(if result[1]==0 {format!("incomplete utf-8 byte sequence from index {}",result[0])}
                else {format!("invalid utf-8 sequence of {} bytes from index {}",result[1],result[0])}),
            3=>Err("missing blob length".into()),
            4=>Err("invalid blob length".into()),
            5=>Err("invalid blob batch response".into()),
            _=>panic!("{tag}"),
        };
        assert_eq!(reply,original_blob(&bytes),"batch {bytes:?}");
        totals[1]+=1;
        let mode=["120000","100755","100644","160000","", "🪵"][(x>>8)%6];
        let kind=["blob","commit","blob","\nblob","\0","blob"][(x>>16)%6];
        let tab=if x%5==1 {""}else{"\t"};
        let entry=format!("{mode} {kind} {x}{tab}{key}");
        let mut fields=[0;5];
        let got=lo_inventory_tree_entry(entry.as_bytes(),&mut fields).unwrap();
        let expected=original_entry(&entry);
        assert_eq!(got,expected.as_ref().err().copied().unwrap_or(0),"{entry:?}");
        if let Ok((name,oid,exec,link))=expected {
            assert_eq!(name,&entry[fields[0] as usize+1..]);
            assert_eq!(oid,&entry[fields[1] as usize..(fields[1]+fields[2]) as usize]);
            assert_eq!((exec,link),(fields[3]!=0,fields[4]!=0));
        }
        totals[2]+=1;
        let mut listing=format!("a{key}\0{x}:1\n2:3\n4:5\n6:7\n8:9\n");
        if x%3==0 {listing.push_str("b\0");}
        if x%4==0 {listing=listing.replace("2:3","18446744073709551616:3");}
        if x%7==0 {listing.pop();}
        let meta=[x as u64,1,2,3,4,5,6,7,8];
        let mut out=[0;2];
        let status=lo_inventory_stat(listing.as_bytes(),&meta,&mut out).unwrap();
        assert_eq!(status,original_stat(&listing,&meta).unwrap_or_else(|e|e),"{listing:?}");
        totals[3]+=1;
    }
    assert!(duplicate>0);
    println!("tree={} blob={} entry={} stat={}",totals[0],totals[1],totals[2],totals[3]);
}
