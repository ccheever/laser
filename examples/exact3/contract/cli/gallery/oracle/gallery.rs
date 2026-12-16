use std::collections::HashSet;
use std::fmt::Write;
#[path="abi/gallery.rs"] mod k;
include!("gallery.in");

fn check_string(s:&str,log:bool) {
    let want=literal(s);
    let first=line_of(s);
    let mut buf=vec![0;want.len()];
    let n=k::cli_gallery_literal(s.as_bytes(),&mut buf).unwrap();
    assert_eq!(n as usize,want.len(),"{s:?}");
    assert_eq!(buf,want.as_bytes(),"{s:?}");
    assert_eq!(k::cli_gallery_line(s.as_bytes()).unwrap() as usize,first.len(),"{s:?}");
    if log {println!("L\t{:?}\t{:?}\t{}",s.as_bytes(),buf,first.len());}
}

fn check_git(data:&[u8],log:bool) {
    let valid=ignored(data).unwrap();
    assert_eq!(k::cli_gallery_ignored(data).unwrap(),valid,"{data:?}");
    if log {println!("G\t{data:?}\t{valid}");}
}

fn main() {
    for text in ["","\r","\n","a\r\nb","\r\r\n","\t\n\"\\","hello","α☃","\u{1f} \u{7e}\u{7f}\u{80}\u{9f}\u{a0}",
                 "\0\u{1}\u{f}\u{10}\u{1b}","\u{10ffff}","\u{2028}"] {
        check_string(text,true);
    }
    for (key,keys) in [("Card",vec!["Gallery","Card_2"]),("Gallery",vec!["Gallery","Card_2"]),
                       ("Card",vec!["Card","Card_2","Gallery"]),("",vec![""]),("x",vec![]),
                       ("X",vec!["X","X_2","X_3","X_4","X_5","X_6","X_7","X_8","X_9"])] {
        let mut taken=keys.iter().map(|x|x.to_string()).collect::<HashSet<_>>();
        let name=unique(key,&mut taken);
        let mut data=Vec::new();
        let mut ends=Vec::new();
        for k in keys {data.extend(k.as_bytes());ends.push(data.len() as u32);}
        let mut dst=vec![0;name.len()];
        let n=k::cli_gallery_unique(key.as_bytes(),&data,&ends,&mut dst).unwrap();
        assert_eq!(n as usize,name.len());
        assert_eq!(dst,name.as_bytes());
        println!("U\t{:?}\t{data:?}\t{ends:?}\t{dst:?}",key.as_bytes());
    }
    let base=b"src\0line\0*\0path\0";
    let mut records=base.repeat(4);
    for n in 0..=records.len() {
        check_git(&records[..n],n%4==0 || records[n-1]==0);
    }
    for (i,c) in [(0,0),(9,b'!'),(9,0),(25,b'!'),(41,b'!'),(48,0)] {
        records[i]=c;
        check_git(&records[..48],true);
        records[i]=base[i%16];
    }
    let mut seed=217u32;
    let mut draw=|| {seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed>>8};
    let mut n=0;
    for _ in 0..std::env::var("GALLERY_COUNT").ok().map(|s|s.parse::<usize>().unwrap()).unwrap_or(1_000_000) {
        let mut text=String::new();
        for _ in 0..draw()%9 {
            let c=match draw()%4 {0=>draw()%160,1=>[9,10,13,34,92][(draw()%5) as usize],_=>draw()%0x110000};
            text.push(char::from_u32(c).unwrap_or('\u{fffd}'));
        }
        check_string(&text,false);
        let mut taken=HashSet::from([text.clone(),format!("{text}_2")]);
        let mut names=text.as_bytes().to_vec();
        names.extend_from_slice(format!("{text}_2").as_bytes());
        let ends=[text.len() as u32,names.len() as u32];
        let name=unique(&text,&mut taken);
        let mut dst=vec![0;name.len()];
        let len=k::cli_gallery_unique(text.as_bytes(),&names,&ends,&mut dst).unwrap();
        assert_eq!(len as usize,name.len(),"{text:?}");
        assert_eq!(dst,name.as_bytes(),"{text:?}");
        let p=(draw()%64) as usize;
        records[p]=[0,b'!',draw() as u8][(draw()%3) as usize];
        check_git(&records[..(draw()%65) as usize],false);
        records[p]=base[p%16];
        n+=1;
    }
    println!("seed 217 pairs {n}");
}
