use exact_game_core::{Data, LookPart, authoring, data};
use authoring::{Authored, Listing};
use data::{DecodeError, Named, Writer, fnv1a};

include!("lookdecode_game.rs");

#[derive(Clone, Data)]
struct Paint {
    #[data(owned)]
    text: String,
    shade: f32,
    id: u32,
}
impl authoring::LookRow for Paint {}
impl authoring::Row for Paint { type Kind = authoring::LookKind; }
struct Paints;
impl Authored for Paints {
    fn list(to: &mut impl Listing) { to.looks::<Paint>(); }
}

fn send(bytes: &[u8]) {
    eprintln!("{}",bytes.len());
    for block in bytes.chunks(8) {
        let mut word=[0u8;8];
        word[..block.len()].copy_from_slice(block);
        eprintln!("{}",u64::from_le_bytes(word));
    }
}

fn exercise<T: Data + Named, A: Authored>(value: T, counted: bool) {
    let name=fnv1a(T::NAME.as_bytes());
    eprintln!("{name}");
    let mut w=Writer::new();
    T::shape().encode(&mut w);
    send(w.as_bytes());
    let base=data::encode(&value);
    let mut cases:Vec<_>=(0..=base.len()).map(|i|base[..i].to_vec()).collect();
    for i in 0..base.len() {
        let mut v=base.clone();
        v[i]^=255;
        cases.push(v);
    }
    let mut extra=base.clone();
    extra.push(0);
    cases.push(extra);
    if !counted {
        for bits in [0x7fc00000_u32,0xffc00000,0x7fc00001,0x7f800001,0x80000000,0x7f800000] {
            let at=base.len()-8;
            let mut v=base.clone();
            v[at..at+4].copy_from_slice(&bits.to_le_bytes());
            cases.push(v);
        }
    }
    eprintln!("{}",cases.len());
    for bytes in cases {
        send(&bytes);
        let row=LookBytes{row:name,key:fnv1a(b"k"),bytes,spelling:"k".into()};
        let mut part=Part{description:7,checksum:0,rows:vec![row]};
        part.checksum=LookPart::decode(&data::encode(&part)).unwrap().digest();
        let wire=LookPart::decode(&data::encode(&part)).unwrap();
        DECODED.set(0);
        let accepted=wire.read::<A>(7).is_ok();
        println!("{}",u8::from(accepted));
        if counted { println!("{}",DECODED.get()); }
    }
}
fn main() {
    exercise::<Paint,Paints>(Paint{text:"bleu 🐟".into(),shade:1.75,id:751},false);
    exercise::<Counted<false>,CountListing<false>>(Counted(470),true);
}
