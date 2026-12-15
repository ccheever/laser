use exact_session_api::*;
use std::io::{Cursor,ErrorKind};
fn main() {
    let limit = 16*1024*1024;
    for (i,n) in [limit+1,limit,limit-1,5,6].into_iter().enumerate() {
        let mut bytes=vec![b' ';n-5];
        bytes.extend_from_slice(b"true\nfalse\n");
        let mut c=Cursor::new(bytes);
        let count = match receive::<bool>(&mut c) {
            Err(e) => {
                assert_eq!(e.kind(), ErrorKind::InvalidData);
                assert!(e.to_string().contains("reply exceeds"));
                assert_eq!(c.position(),0);
                -1
            }
            Ok(Some(true)) => {
                let read=c.position();
                assert_eq!(receive::<bool>(&mut c).unwrap(),Some(false));
                assert_eq!(receive::<bool>(&mut c).unwrap(),None);
                read as i64
            }
            _ => panic!(),
        };
        println!("pub fn test_frame{i}() -> bool:\n\treturn sa_chunk(held: 0, count: {n})=={count} and sa_next(held: {}, chunk: b\"true\\x0afalse\\x0a\")=={}\n", n-5, count.min(5));
    }
}
