fn vector(name: &str, fields: &[&[u8]]) {
    let b = fields.concat();
    let ok = match name {
        "cover" => k::col_case_cover(&b),
        "origin" => k::col_case_origin(&b),
        "shape" => k::col_case_shape(&b),
        "paged" => k::col_case_paged(&b),
        "head" => k::col_case_head(&b),
        "read" => k::col_case_read(&b),
        "job" => k::col_case_job(&b),
        "decode" => k::col_case_decode(&b),
        "locator" => k::col_case_locator(&b),
        "cut_read" => k::col_case_cut_read(&b),
        _ => unreachable!(),
    };
    assert_eq!(ok, Ok(true), "{name} Rust vector {fields:02x?}");
}
fn main() {
    let mut r = Stream(0xc011_ec71_0a12_3456);
    let mut extra = Stream(0x636f6c6c65637421);
    let mut n = 0;
    for i in 0..N {
        private::generate(&mut r, i);
        retired::generated(&mut extra, i);
        private::search(&mut extra, i);
        installed::generate(&mut r, i);
        let mut b =
            cp::Checkpoint::new(1, (r.next() as u32).max(1), r.pick(2) == 0, [i as u8; 32]).write();
        if r.pick(2) == 0 {
            b[0] = 3;
            b[1..9].copy_from_slice(&r.next().to_be_bytes());
            b.extend((r.next() as u32).to_be_bytes());
            b.extend((if b[17] == 1 { u32::MAX } else { 0 }).to_be_bytes());
        }
        r.alter(&mut b, i);
        vector("read", &[&[cp::Checkpoint::read(&b).is_ok().into()], &b]);
        jobs::generate(&mut r, i);
        records::generate(&mut r, i);
        positions::generate(&mut r, i);
        n += 1;
    }
    for name in [
        "cover",
        "number",
        "split_version",
        "catalog",
        "retired_space",
        "change_search",
        "origin",
        "shape",
        "paged",
        "head",
        "read",
        "job",
        "decode",
        "locator",
        "cut_read",
    ] {
        println!("{name} {n}");
    }
}
