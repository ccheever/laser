mod rotations { include!("audit_rotations.rs"); }
fn emit(tag:&str,bytes:&[u8],_:usize) {
    assert_eq!(tag,"rotations");
    assert_eq!(bytes,include_bytes!("audit_rotations.bin"));
}
#[test]
fn rotation_words_match_stock() {
    rotations::record();
}
#[test]
fn reject_excess_turns() {
    let s=crate::Spring::new(0.,f32::MAX,0.,1.);
    assert!(s.check(1).is_err());
}

#[test]
fn duplicate_directory_entry() {
    let clip=crate::Clip::build("duplicate",3).finish().unwrap();
    assert!(crate::Library::new(vec![clip.clone(),clip],vec![]).is_err());
}

#[test]
fn cursor_interpolates_named_channel() {
    use crate::{Clip, Cursor, Key, Kind, Mode, ONE};
    use exact_game_core::Tick;
    let clip=Clip::build("lane",10)
        .channel("y",Kind::Number,vec![Key::linear(0,0.0f32),Key::linear(10,-2.0f32)])
        .finish().unwrap();
    let cursor=Cursor{start:Tick(1000),rate:ONE,mode:Mode::Once};
    let y=cursor.sample(&clip,Tick(1002),0.5).get::<f32>("y").unwrap();
    assert_eq!(y.to_bits(),(-0.5f32).to_bits());
}
