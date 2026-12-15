use exact_game_core::data::refusal::{Argument,Refusal};
for (ch,n,last) in [("a",1024,""),("λ",600,"λ"),("λ",500,"tail-that-pushes-over-the-1024-byte-limit"),("世",341,"xy"),("λ",512,"")] {
    let mut r=Receipt::new();
    r.write_str(&ch.repeat(n)).unwrap();
    r.write_str(last).unwrap();
    if r.cut {r.write_str("ignored-after-cut").unwrap();}
    println!("receipt {} {n} {} {}",crate::hex(ch.as_bytes()),crate::hex(last.as_bytes()),crate::hex(&r.bytes[..r.len]));
}
let f=f64::from(f32::MAX);
for (code,arguments) in [
    ("E0205",vec![Argument::Float((-1e-30f32).to_bits())]),
    ("E0246",vec![Argument::Owned("x".repeat(1100))]),
    ("E0353",vec![Argument::Unsigned(0),Argument::Float64((2.*f*f).sqrt().to_bits()),Argument::Float64(f.to_bits())]),
    ("E0340",vec![Argument::Unsigned(0)])] {
    let v=Refusal{code,arguments};
    let mut bytes=vec![];
    v.write(|part|{bytes.extend_from_slice(part);Ok::<(),()>(())}).unwrap();
    let mut r=Receipt::new();
    r.write_refusal(&v);
    println!("typed {} {}",crate::hex(&bytes),crate::hex(&r.bytes[..r.len]));
}
