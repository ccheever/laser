#[allow(dead_code, unused_imports)]
mod binding {
    include!(concat!(env!("TMPDIR"), "/paragraph/paragraph.rs"));
}
use binding::host::Session;
fn take<'a>(s: &mut &'a [u8], n: usize) -> &'a [u8] {
    let (a, b) = s.split_at(n);
    *s = b;
    a
}
fn u(s: &mut &[u8]) -> u32 {
    u32::from_le_bytes(take(s, 4).try_into().unwrap())
}
fn words<const N: usize>(s: &mut &[u8]) -> [u32; N] {
    std::array::from_fn(|_| u(s))
}
fn main() {
    let mut session = Session::new(1).unwrap();
    mappings(&mut session);
    windows(&mut session);
    for kind in ["paragraph", "views"] {
        let data = std::fs::read(format!("{kind}.bin")).unwrap();
        for page in [1, 7, 128, 257] {
            let mut stream = data.as_slice();
            let (mut cases, mut total, mut pending) = (0, 0, 0);
            while !stream.is_empty() {
                let bytes = u(&mut stream);
                let mut s = take(&mut stream, bytes as usize);
                let [flags, steps, yields, remaining, items, n, edges] = words(&mut s);
                session.create(0).unwrap();
                assert!(session.begin(0, flags, steps as u8, 1).unwrap());
                let mut paused = 0;
                for id in 0..items {
                    let meta = words::<8>(&mut s);
                    let len = u(&mut s);
                    let text = take(&mut s, len as usize);
                    loop {
                        assert_eq!(session.request(0,items).unwrap(),i64::from(id));
                        let status = session.ingest(0, text, &meta, u32::MAX).unwrap();
                        if status == 0 {
                            break;
                        }
                        assert_eq!(status, 1);
                        assert_eq!(session.properties(0).unwrap(), -1);
                        paused += 1;
                        assert!(paused <= yields);
                    }
                }
                loop {
                    assert_eq!(session.request(0,items).unwrap(),-2);
                    let status = session.finish(0).unwrap();
                    if status == 0 {
                        break;
                    }
                    assert_eq!(status, 1);
                    assert_eq!(session.count(0).unwrap(), -1);
                    paused += 1;
                    assert!(paused <= yields);
                }
                assert_eq!(paused, yields);
                pending += paused;
                assert_eq!(u32::from(session.steps(0).unwrap()), remaining);
                assert_eq!(session.count(0).unwrap(), i64::from(n));
                assert_eq!(session.edge_count(0).unwrap(), i64::from(edges));
                let mut cells = vec![0; n as usize * 7];
                for (step, b) in cells.chunks_mut(page * 7).enumerate() {
                    assert!(session.project(0, (step * page) as u32, b).unwrap());
                    for c in b.chunks(7) {
                        assert_eq!(&c[..5], words::<5>(&mut s));
                    }
                }
                let mut list = vec![0; edges as usize * 2];
                for (step, b) in list.chunks_mut(page * 2).enumerate() {
                    assert!(session.read_edges(0, (step * page) as u32, b).unwrap());
                    for &v in b.iter() {
                        assert_eq!(v, u(&mut s));
                    }
                }
                if kind == "views" {
                    assert_eq!(session.properties(0).unwrap(), i64::from(u(&mut s)));
                    for c in cells.chunks(7) {
                        let [k, id, b, _, shape] = words(&mut s);
                        assert_eq!(c[0], b);
                        assert_eq!(c[5], if k == 4 { id } else { u32::MAX });
                        assert_eq!(c[6], shape);
                    }
                    let _ = take(&mut s, 16 * (n as usize + 1));
                }
                assert_eq!(s.len(), 0);
                session.destroy(0).unwrap();
                cases += 1;
                total += n;
            }
            println!("{kind} page={page} cases={cases} cells={total} yields={pending}");
        }
    }
}

fn windows(s: &mut Session) {
    for (source,expected,borrowed) in [
        ("","",true), ("a b","a b",true), ("a ","a",false), (" ","",false),
        (" a","a",false), ("a  b","a b",false), ("a\tb","a b",false),
        ("a\rb","a b",false), ("a\nb","a b",false), ("中🦀中","中🦀中",true),
        ("a \u{2067}b","a \u{2067}b",true),
        ("a \u{2067} \u{200f}\t b ","a \u{2067}\u{200f}b",false),
        ("\u{200b} \n b","\u{200b}b",false), ("a \r\u{200b}","a\u{200b}",false),
        ("a  \u{200b}","a \u{200b}",false), ("\u{200b}\t b","\u{200b} b",false),
        ("a \u{200f}\u{200e} \u{61c}\r\n","a\u{200f}\u{200e}\u{61c}",false),
        ("\u{200f} \u{2067}a\u{2069}  b","\u{200f}\u{2067}a\u{2069} b",false),
    ] {
        for size in [4,5,6,7,64] {
            s.create(0).unwrap();
            let mut dst=Vec::new();
            let mut reply=[0;2];
            let mut result=Vec::new();
            let mut calls=0;
            loop {
                calls+=1;
                assert!(calls<=4*source.len()+3);
                let start=reply[0] as usize;
                let end=source.floor_char_boundary((start+size).min(source.len()));
                let part=&source.as_bytes()[start..end];
                let status=s.window(0,part,source.len() as u64,&mut dst,&mut reply).unwrap();
                result.extend_from_slice(&dst[..reply[1] as usize]);
                match status {
                    -3=>{assert!(borrowed); break;}
                    -2=>{assert!(dst.is_empty() && !borrowed); dst.resize(size+1,0);}
                    1=>(),
                    0=>{assert!(!borrowed); assert_eq!(result,expected.as_bytes(),"{source:?}"); break;}
                    _=>panic!("unexpected reply {status}"),
                }
            }
            assert_eq!(s.window(0,b"",source.len() as u64,&mut dst,&mut reply).unwrap(),-1);
            s.destroy(0).unwrap();
        }
    }
    s.create(0).unwrap();
    assert_eq!(s.request(0,0).unwrap(),-1);
    assert_eq!(s.window(0,b"x",1,&mut [],&mut [0;1]).unwrap(),-1);
    assert_eq!(s.window(0,b"x",0,&mut [],&mut [0;2]).unwrap(),-1);
    assert_eq!(s.window(0,b"",1,&mut [],&mut [0;2]).unwrap(),-1);
    assert_eq!(s.window(0,b"\xff",1,&mut [],&mut [0;2]).unwrap(),-1);
    assert_eq!(s.window(0,b" ",1,&mut [],&mut [0;2]).unwrap(),-2);
    assert_eq!(s.window(0,b" ",1,&mut [0],&mut [0;2]).unwrap(),-1);
    s.destroy(0).unwrap();
    s.create(0).unwrap();
    assert!(s.begin(0,3,0,0).unwrap());
    assert_eq!(s.window(0,b"x",1,&mut [],&mut [0;2]).unwrap(),-1);
    assert_eq!(s.request(0,2).unwrap(),0);
    assert_eq!(s.request(0,1).unwrap(),-3);
    assert_eq!(s.request(0,1).unwrap(),0);
    assert_eq!(s.ingest(0,b"x",&[0,0,0,0,0,1,0,0],1).unwrap(),0);
    assert_eq!(s.request(0,0).unwrap(),-1);
    assert_eq!(s.request(0,1).unwrap(),-2);
    assert_eq!(s.finish(0).unwrap(),0);
    assert_eq!(s.request(0,1).unwrap(),-1);
    s.destroy(0).unwrap();
}

fn mappings(s:&mut Session) {
    s.create(0).unwrap();
    assert!(!s.map_append(0,3,&[]).unwrap());
    for (mode,n) in [(0,6),(1,1),(2,4)] {
        assert!(!s.map_append(0,mode,&vec![0;n]).unwrap());
    }
    assert!(s.map_append(0,1,&[0,97,1,0x1f600]).unwrap());
    assert!(s.map_append(0,0,&[5,32,100,3,9,0,0,6,0xe9,7,7,0,0,0]).unwrap());
    let mut page=[0;20];
    assert!(s.map_read(0,0,&mut page).unwrap());
    assert_eq!(page,[0,1,0,1,0,1,5,1,5,0,5,6,100,3,9,6,8,7,7,0]);
    assert!(s.map_read(0,4,&mut []).unwrap());
    assert!(!s.map_read(0,5,&mut []).unwrap());
    assert!(!s.map_read(0,1,&mut page).unwrap());
    assert!(!s.map_read(0,0,&mut [0;4]).unwrap());
    assert!(!s.begin(0,0,0,0).unwrap());
    assert_eq!(s.window(0,b"x",1,&mut [],&mut [0;2]).unwrap(),-1);
    s.destroy(0).unwrap();
    s.create(0).unwrap();
    assert!(s.map_append(0,2,&page).unwrap());
    let mut part=[0;10];
    assert!(s.map_read(0,2,&mut part).unwrap());
    assert_eq!(part,page[10..]);
    assert!(!s.map_append(0,1,&[8,97,10,97]).unwrap());
    assert!(!s.map_read(0,0,&mut page).unwrap());
    s.destroy(0).unwrap();
    s.create(0).unwrap();
    assert!(!s.map_append(0,1,&[u32::MAX,97]).unwrap());
    s.destroy(0).unwrap();
    s.create(0).unwrap();
    assert!(s.begin(0,0,0,0).unwrap());
    assert!(!s.map_append(0,1,&[0,97]).unwrap());
    assert!(!s.map_read(0,0,&mut []).unwrap());
    s.destroy(0).unwrap();
}
