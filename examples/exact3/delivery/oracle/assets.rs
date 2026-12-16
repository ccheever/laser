use super::{common::*, literal};
use exact_delivery::{ActiveRelease,Error};
use std::io::{Read,Seek,SeekFrom};

pub fn replay() {
    for name in ["", "/", "a//b", "p", "./q","ok/..","ok/.","../abc","a:b","a\\b","a\0b","a\u{85}", "a\u{7f}", "ok/猫","\u{9e}","\u{9f}","\u{a0}","...","..a","a/../b","./.","猫/é/..x","a/\u{80}","a/\u{a0}"]{
        let f=Fixture::new();
        let m=f.manifest(&[(name,b"abc")]);
        let result=f.open().stage_update(f.signed(1,&m).input(),SCHEMA);
        assert!(matches!(result,Ok(_)|Err(Error::AssetPath(_))),"{result:?}");
        println!("del_expect_path(name: {},expected: {})",literal(name.as_bytes()),result.is_ok());
    }
    for (pid,attempt,seconds,nanos) in [(0,0,0,0),(123,63,0,7),(8,1,1,0),(9,20,123,999999999),(u32::MAX,63,u64::MAX,3)]{
        let nonce=std::time::Duration::new(seconds,nanos).as_nanos();
        let name=format!("{pid}-{nonce}-{attempt}");
        println!("del_expect_name(pid: {pid},attempt: {attempt},seconds: {seconds},nanos: {nanos},expected: {})",literal(name.as_bytes()));
    }
    let f=Fixture::new();
    let mut store=f.open();
    let id=f.install(&mut store,1,&[("plan",b"abcdef")]);
    let g=store.open_generation(ActiveRelease::Staged(id)).unwrap();
    for name in ["plan","missing"]{
        let code=match g.open_asset(name){Ok(_)=>7,Err(Error::MissingAsset(_))=>8,_=>panic!()};
        println!("del_expect_asset(present: {})=={code}",name=="plan");
    }
    use SeekFrom::*;
    for (mode, seek) in [(1, Current(-10)), (2, End(-10))] {
        let mut cursor=std::io::Cursor::new([0u8;10]);
        cursor.set_position(10);
        let value=cursor.seek(seek).unwrap();
        println!("del_expect_zero(mode: {mode},expected: {value})");
    }
    for (start,seek) in [(0,Start(0)),(1,Current(-2)),(2,Current(-1)),(2,End(-2)),(0,End(8)),
                         (0,Start(u64::MAX)),(u64::MAX,Current(1)),(3,End(i64::MIN)),(6,Current(0)),
                         (2,End(-6)),(2,End(-7)),(5,End(0)),(u64::MAX,End(i64::MAX)),
                         (1,End(-1)),(2,Current(i64::MIN)),(1,Start(4))] {
        let mut asset=g.open_asset("plan").unwrap();
        asset.seek(Start(start)).unwrap();
        let ok=asset.seek(seek).is_ok();
        let mut buf=[0;3];
        let count=asset.read(&mut buf).unwrap();
        let end=asset.stream_position().unwrap();
        let (mode,d,neg)=match seek {
            Start(n)=>(0,n,false),Current(n)=>(1,n.unsigned_abs(),n<0),End(n)=>(2,n.unsigned_abs(),n<0)
        };
        println!("del_expect_cursor(start: {start},mode: {mode},distance: {d},negative: {neg},ok: {ok},end: {end},expected: {})",literal(&buf[..count]));
    }

    for keys in [["a","ab","b"],["app.js","app.js.map","index.html"],["a","aa","aaa"]] {
        let map:std::collections::BTreeMap<_,_>=keys.into_iter().map(|k|(k,())).collect();
        let names=keys.concat();
        let a=keys[0].len();
        let b=a+keys[1].len();
        for key in keys.into_iter().chain(["","a.","app.js.m","app.js.map!","aaaa"]) {
            let at=map.keys().position(|k|*k==key).unwrap_or(map.len());
            println!("del_expect_prefix(names: {},a: {a},b: {b},key: {},index: {at})",literal(names.as_bytes()),literal(key.as_bytes()));
        }
    }
}
