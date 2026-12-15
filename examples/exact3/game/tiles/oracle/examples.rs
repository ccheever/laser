use exact_game_asset::{catalogue, record, Cells, Entry, Kind, Place, Sampling, START};
fn bytes(v: &[u8]) -> String {
    v.iter().map(|b| format!("\\x{b:02x}")).collect()
}
pub fn vectors() {
    let pixels = [40, 180, 60, 255].repeat(4);
    let image = record::write_picture(
        [2, 2],
        Sampling::Nearest,
        0,
        record::Cut::Grid { cols: 1, rows: 1 },
        &pixels,
    );
    let mut hash = exact_game_core::data::Hasher::new();
    hash.bytes(&image);
    let digest = hash.finish();
    let entry = Entry {
        handle: 10,
        digest,
        group: START,
        bytes: image.len() as u32,
        kind: Kind::Picture,
        place: Place::Own,
        sampling: Sampling::Nearest,
        border: 0,
        layer: u32::MAX,
        origin: [0, 0],
        size: [2, 2],
        cells: Cells::Grid([1, 1]),
        keepers: 1,
    };
    let cat = catalogue::write(2, [0, 0], &[entry], &[]);
    #[cfg(debug_assertions)]
    println!(
        "unchecked refused {}",
        std::panic::catch_unwind(|| crate::picture::unchecked(cat.clone())).is_err()
    );
    crate::picture::kept::<false>(cat.clone(), digest, image.clone());
    crate::picture::kept::<true>(cat.clone(), digest, image.clone());
    println!("pub fn test_asset_bytes() -> bool:\n\tvar image: FixedArray[u8,{}]=fixed_new()\n\tvar cat: FixedArray[u8,{}]=fixed_new()",image.len(),cat.len());
    println!(
        "\tif gt_pixels(edit dst: image.as_mut_slice())!={}: return false",
        image.len()
    );
    println!(
        "\tif gt_catalogue(bytes: image.as_slice(),edit dst: cat.as_mut_slice())!={}: return false",
        cat.len()
    );
    println!(
        "\treturn image.as_slice().eq_at(0,b\"{}\") and cat.as_slice().eq_at(0,b\"{}\")",
        bytes(&image),
        bytes(&cat)
    );
    let fixture = std::env::var("GT_FIXTURE").unwrap();
    let hash = u64::from_str_radix(fixture.trim().strip_prefix("0x").unwrap(), 16).unwrap();
    println!("pub fn test_fixture_pin() -> bool:\n\tvar buf: FixedArray[u8,19]=fixed_new()\n\tif gt_fixture(hash: {hash},wasm: true,edit dst: buf.as_mut_slice())!=0: return false");
    println!("\tif gt_fixture(hash: {hash},wasm: false,edit dst: buf.as_mut_slice())!=19: return false\n\treturn buf.as_slice().eq_at(0,b\"{}\")",bytes(fixture.as_bytes()));
}
