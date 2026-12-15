// The same generated entry points as the runtime adapter. In the negative
// control every call returns early, leaving the output unpublished.
include!("audit_ffi.rs");
fn main() {
    let mut m = [0; 4];
    let mut v = [0; 2];
    let mut dst = [0; 32];
    let mut text = [0; 256];
    let program = [1, 1, 0, 1, 1];
    let mut d = [0; 18];
    d[10] = u32::MAX;
    let probes = [
        cp_margin_parse(b"3px", &mut m) == Ok(0) && m[0] == 3f64.to_bits(),
        cp_lists_default(&mut m) == Ok(0) && m[0] == 100f64.to_bits(),
        cp_margin_resolve(&[3f64.to_bits(), 0, 0, 0], 0, &mut v) == Ok(0) && v[0] == 3f64.to_bits(),
        cp_lists_lookup(b"node.List") == Ok(1),
        cp_lists_repair_for(b"list.window-unlinked") == Ok(1),
        cp_lists_repair(2, 0, &mut text).unwrap() > 0 && text[0] == b'.',
        cp_lists_owned_option(37) == Ok(true),
        cp_cells_authored(&program) == Ok(true),
        cp_cells_dispatch(&program, 3) == Ok(2),
        cp_cells_apply(&program, &[0], &mut dst) == Ok(0) && dst[0] == 13,
        cp_lists_predicate(0, false) == Ok(3),
        cp_lists_query(&d, &[], 1, 0, 0, &mut dst) == Ok(1) && dst[0] == 0,
    ];
    let missed = probes.iter().filter(|v| !**v).count();
    println!("{} {missed}", probes.len());
    assert_eq!(missed, 0);
}
