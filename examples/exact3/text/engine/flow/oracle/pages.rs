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
                for _ in 0..items {
                    let meta = words::<8>(&mut s);
                    let len = u(&mut s);
                    let text = take(&mut s, len as usize);
                    loop {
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
