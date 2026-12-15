// Linked to the unmodified public interface. The sibling modules in the
// scratch example extend the Rust tests' own game definitions and helpers.
#![allow(dead_code, unused_imports, unexpected_cfgs)]
use exact_game_web::{core, Entry, Reader, Session, WebGame};
use exact_game_session::refusal;
#[path="canvas2d/game.rs"] mod game;
#[path="probe/time.rs"] mod time;
#[path="probe/room.rs"] mod room;
#[path="probe/embed.rs"] mod embed;
#[path="probe/schema.rs"] mod schema_cases;
#[path="probe/guard.rs"] mod guard_cases;
#[path="probe/supplied.rs"] mod supplied_cases;
#[path="probe/caps.rs"] mod caps;
#[path="probe/packets.rs"] mod packets;
#[path="probe/panic.rs"] mod receipt;
use game::Walk;

fn hex(bytes:&[u8])->String {
    bytes.iter().map(|b|format!("{b:02x}")).collect()
}
fn snapshot(tag:&str,s:&Session,status:u32){
    let h=|bytes:&[u8]| {
        let mut h=exact_game_core::data::Hasher::new();
        h.bytes(bytes);
        h.finish()
    };
    println!("trace {tag} {status} {} {} {} {} {} {} {} {} {}",s.next_tick(),s.clamped(),
             s.panicked(),s.code,h(s.message_bytes()),s.output.len(),h(&s.output),s.arena_len(),s.staged());
}
fn main(){
    std::panic::set_hook(Box::new(|info| eprintln!("{info}")));
    for n in [0,1,7,8,9,16] {
        let mut s=Session::new(1,0);
        s.bytes=vec![0;n];
        let c=s.make::<Walk>();
        snapshot("make",&s,c);
    }
    let mut s=Session::new(1,0);
    s.bytes=7u64.to_le_bytes().to_vec();
    assert_eq!(s.make::<Walk>(),0);
    for &(w,h,dpr) in &[(32.,32.,1.),(100.,100.,1.),(544.,544.,1.),(31.,14.,1.5)] {
        let c=if w==32. {s.attach(0,w,h,dpr)}else{s.resize(0,w,h,dpr)};
        snapshot("size",&s,c);
        if c==0 {println!("size {}",hex(&s.output));}
    }
    assert_eq!(s.state(),0);
    println!("state {} {} {}",s.world().unwrap().tick().0,s.world().unwrap().hash(),hex(&s.output));
    for now in [f64::NAN,-1., f64::INFINITY,0.,0.125,17.,34.] {
        let c=s.live(now);
        snapshot("live",&s,c);
        if c==0 {println!("turn {}",hex(&s.output));}
    }
    for bytes in [&b""[..], &[0;11], &[1;12], &[255;12]]{
        let mut fresh=Session::new(1,0);
        fresh.bytes=bytes.to_vec();
        let c=fresh.adopt_staged::<Walk>(0);
        println!("adopt {} {} {} {}",bytes.len(),bytes.first().unwrap_or(&0),c,hex(fresh.message_bytes()));
    }
    let mut s=Session::new(1,0);
    s.bytes=7u64.to_le_bytes().to_vec();
    assert_eq!(s.make::<Walk>(),0);
    assert_eq!(s.save_with_content(),0);
    let mut staged=Session::new(1,0);
    staged.bytes=[&0u32.to_le_bytes()[..],&7u64.to_le_bytes(),&s.output].concat();
    let code=staged.adopt_staged::<Walk>(0);
    snapshot("adopted",&staged,code);
    assert_eq!(code,0);
    println!("adopted {}",hex(&staged.output));
    let code=staged.probe_fork();
    snapshot("probe",&staged,code);
    assert_eq!(code,0);
    println!("probe {}",hex(&staged.output));
    for text in [&b"0\tleft\n+1\tright\r\n256\tinvalid\n"[..],&[255]]{
        staged.bytes=text.to_vec();
        let code=staged.reconcile_actions();
        snapshot("reconcile",&staged,code);
    }
    let code=staged.holding_actions();
    snapshot("holding",&staged,code);
    let code=staged.commit_staged();
    snapshot("commit",&staged,code);
    for text in [&b""[..],b"act KeyF",b"move KeyI KeyK KeyJ KeyL",b"look PointerMotion",
                 b"\nabc\tKeyA\n",b"a b c",b"\x00",b"a KeyA\n\xff",b"act KeyF\nact KeyF",b"\xc2\xa0go\tKeyF"] {
        let result=exact_game_web::devices::rows(text);
        println!("binding {} {}",hex(text),result.err().map_or_else(||"ok".into(),|e|hex(e.sentence.as_bytes())));
    }
    use exact_game_web::devices::*;
    for index in [0,1,3,4,5,6,16,17,u32::MAX] {
        for kind in 0..4 {
            s.stamp(10.);
            let c=match kind {
                0=>button(&mut s,index,true),
                1=>pointer(&mut s,[0.;2],[0.;2],index),
                2=>pad_button(&mut s,0,index,true),
                _=>pad_axis(&mut s,0,index,1.),
            };
            println!("control {kind} {index} {c} {}",s.code);
        }
    }
    time::probe();
    room::probe();
    embed::probe();
    schema_cases::probe();
    guard_cases::probe();
    supplied_cases::probe();
    caps::probe();
    packets::probe();
    receipt::probe();
}
