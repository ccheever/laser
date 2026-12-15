use exact_game_core::{data::DecodeError, Identity, LoadError, Sim};
use exact_game_drift::{Args, Drift};

fn drift(logic: u64, content: u64) -> Vec<u8> {
    let mut sim = Sim::new::<Drift>(Args::default(), 23, Identity { logic, content }).unwrap();
    sim.step(3);
    sim.save()
}

fn head(bytes: &[u8]) {
    let (code, version, logic, content, at) = match Sim::identity_of(bytes) {
        Ok(id) => (0, u32::from_le_bytes(bytes[8..12].try_into().unwrap()), id.logic, id.content, 0),
        Err(LoadError::NotASave) => (1, 0, 0, 0, 0),
        Err(LoadError::Version {saved}) => (2, saved, 0, 0, 0),
        Err(LoadError::Decode(DecodeError::End{at})) => (3, 0, 0, 0, at),
        other => panic!("{other:?}"),
    };
    for b in bytes { print!("{b:02x}"); }
    println!("\t{code} {version} {logic} {content} {at}");
}

fn main() {
    let mut save = drift(0x1d, 0x2e);
    head(&save);
    for end in 0..=28 { head(&save[..end]); }
    for i in 0..8 {
        save[i] ^= 1;
        head(&save[..28]);
        save[i] ^= 1;
    }
    let mut seed = 0x1337d1u64;
    for v in [99, 0, 2, 3, 4, 5, 6, u32::MAX] {
        save[8..12].copy_from_slice(&v.to_le_bytes());
        for len in [12, 27, 28, 29] {
            for b in &mut save[12..28] {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                *b = (seed >> 37) as u8;
            }
            head(&save[..len]);
        }
    }
}
