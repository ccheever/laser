//! @ref LLP 0048.002#trial-design — extract the existing private
//! test artifact. No encoding, lowering or fallback in this driver.
use laser_pilot::region::{Region, trial::LIMIT};
use std::{env, fs};

fn main() {
    let mut args = env::args().skip(1);
    let src = fs::read_to_string(args.next().unwrap()).unwrap();
    let listing = fs::read_to_string(args.next().unwrap()).unwrap();
    let beam = laser_syntax::compact::lower(&src).unwrap();
    let module = laser_ir::elaborate_k("region", &beam, &[], None).0;
    assert!(!module.has_errors(), "{:?}", module.diagnostics);
    let region = Region::parse(&module, &listing).unwrap();
    let digest = args.next().unwrap();
    let entry = args.next().unwrap_or_else(|| "downsample".into());
    let (proof, leaf) = region.direct_caller(&entry, LIMIT).unwrap();
    let (frame, _) = region.exact_caller(&entry, LIMIT).unwrap();
    assert_eq!(proof, frame);
    assert_eq!(leaf.guards, 0);
    assert_eq!(leaf.words.len(), region.report().instructions.len());
    let hash = laser_sunfish::blake3_hex(
        &leaf
            .words
            .iter()
            .flat_map(|x| x.to_le_bytes())
            .collect::<Vec<_>>(),
    );
    assert_eq!(hash, digest, "replay leaf");
    fs::write("body.s", leaf.assembly).unwrap();
    fs::write("expected.rs", format!("&{:?}", leaf.words)).unwrap();
}
