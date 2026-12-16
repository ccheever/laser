// The reference crate is unmodified. Keep the seed and first differing
// input in every failure so that one iteration can be replayed directly.
use exact_layout::*;
include!("tree.rs");

fn main() {
    let rules=[WhiteSpace::Normal,WhiteSpace::Nowrap,WhiteSpace::Pre,
        WhiteSpace::PreWrap,WhiteSpace::PreLine,WhiteSpace::BreakSpaces];
    let mut t=SimpleTree::default();
    let node=t.insert(None,BoxStyle::default());
    let mut style=BoxStyle{display:Display::Contents,..Default::default()};
    style.writing.mode=WritingMode::SidewaysRl;
    let mut m=[0;80];
    let mut h=vec![0;16384];
    let mut dst=vec![0;32769];
    let mut data=[0;27];
    data[0]=style.display as u32;
    data[1]=style.writing.mode as u32;
    let mut seed=0x5eed1248u32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed};
    let mut count=0;
    let mut retries=0;
    let mut invalid=0;
    let mut steps=0;
    let mut text=Vec::new();
    let mut paged=0;
    for i in 0usize.. {
        if paged>=1_000_000 {break}
        let rule=rules[(i/8192)%6];
        let ts=TextStyle{white_space:rule,..Default::default()};
        if i%8192==0{t.set_text_style(node,ts.clone());}
        text.clear();
        if i%2048==0 {
            let n=[0,1,127,128,129,16383,16384,16385,32767,32768,32769][(i/2048)%11];
            text.resize(n,32);
            if n>0 && next()%2!=0{text[n-1]=b'x'}
        } else {
            for _ in 0..(next()>>26) {
                match (next()>>24)%16 {
                    0..=4=>text.push(b' '),5=>text.push(9),6=>text.push(12),
                    7=>text.extend_from_slice(b"\r\n"),8=>text.push(10),9=>text.push(13),
                    10=>text.push((next()>>25) as u8),
                    11=>text.extend_from_slice("🦀".as_bytes()),
                    12=>text.extend_from_slice("あ".as_bytes()),
                    13=>text.extend_from_slice("é".as_bytes()),
                    _=>text.push(b'x')
                }
            }
        }
        let check=||format!("seed 0x5eed1248 case {i} rule {rule:?} bytes {text:?}");
        let bytes=&text[..];
        let s=std::str::from_utf8(bytes).unwrap();
        t.set_text(node,s.into());
        let before=m;
        let mut status=la_tree_project_text(&mut m,&mut h,bytes,&mut dst).unwrap();
        if status==1 {
            let needed=h[0] as usize+2+bytes.len().div_ceil(8);
            assert!(needed>h.len() && before==m,"{}",check());
            h.resize(needed.max(h.len()*2),0);
            retries+=1;
            status=la_tree_project_text(&mut m,&mut h,bytes,&mut dst).unwrap();
        }
        assert_eq!(status,0,"{}",check());
        assert_eq!(&dst[..bytes.len()],t.text(node).as_bytes(),"{}",check());
        let rendered=rendered_text(&t,node);
        assert_eq!(la_rendered_text(bytes,rule as u32).unwrap(),rendered,"{}",check());
        let mut ticket=[0;8];
        let version=i as u64+1;
        assert!(la_tree_page_open(&mut ticket,1,2,version,bytes.len() as u64).unwrap(),"{}",check());
        dst[..bytes.len()].fill(0xff);
        for (page,chunk) in bytes.chunks(16384).enumerate() {
            let at=page*16384;
            assert!(la_tree_page_write(&mut ticket,at as u64,chunk,&mut dst[at..at+chunk.len()]).unwrap(),"{}",check());
        }
        assert_eq!(&dst[..bytes.len()],t.text(node).as_bytes(),"{}",check());
        assert_eq!(la_tree_page_hold(&mut ticket,1,2,version,true).unwrap(),1,"{}",check());
        let mut pos=[0;9];
        let mut checkpoint=[0;9];
        let mut scan=TextScan::default();
        loop {
            let expected=scan.step(&t,node);
            let got=la_text_scan_step(&mut checkpoint,bytes,1,node.index,node.generation,1,1,rule as u32,true).unwrap();
            assert_eq!(got,expected.map_or(2,u32::from),"{}",check());
            if !bytes.is_empty(){
                let at=pos[0] as usize;
                let end=(at+16384).min(bytes.len());
                let page=la_tree_page_scan(&ticket,&dst[at..end],node.index,node.generation,rule as u32,&mut pos).unwrap();
                assert_eq!(page,expected.map_or(2,u32::from),"{}",check());
            }
            steps+=1;
            if expected.is_some(){break}
        }
        assert_eq!(la_tree_page_hold(&mut ticket,1,2,version,false).unwrap(),1,"{}",check());
        assert_eq!(la_tree_page_hold(&mut ticket,1,2,version,false).unwrap(),2,"{}",check());
        paged+=usize::from(!bytes.is_empty());
        data[3]=rule as u32;
        data[4]=la_tree_classify(bytes).unwrap();
        let mut state=[0;2];
        for part in bytes.chunks(16384){
            match la_tree_class_page(&mut state,part).unwrap(){
                1=>(), 2=>break, _=>panic!("{}",check())
            }
        }
        assert_eq!(&ticket[5..7],&state,"{}",check());
        assert_eq!((state[1]<<32)|state[0],la_tree_classify_stored(bytes).unwrap(),"{}",check());
        assert_eq!(la_tree_classify_stored(bytes).unwrap() as u32,data[4],"{}",check());
        let refusal=style.layout_refusal(s,&ts);
        let tag=match refusal{None=>0,Some(LayoutRefusal::UnsupportedWritingMode)=>1,_=>panic!("{}",check())};
        assert_eq!(la_tree_project_admission(&data).unwrap(),tag,"{}",check());
        count+=1;
        if i%16==0 {
            let bad=[0xff,0x80,0xc0,0xe0,0xf5,0xed,0xfe,0xf0][i/16%8];
            text.push(bad);
            assert!(std::str::from_utf8(&text).is_err());
            let old=m;
            let status=la_tree_project_text(&mut m,&mut h,&text,&mut dst).unwrap();
            assert!(status==1 && old==m,"invalid input {i} {text:?}");
            invalid+=1;
        }
    }
    println!("{count} {steps} {invalid} {retries} {paged}");
}
