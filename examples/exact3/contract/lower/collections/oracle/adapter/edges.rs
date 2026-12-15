// Some exports are normally reached only from a consumer outside the
// default Rust suites. Give those projections a real binding-level test.
use super::k;
#[test]
fn theme_and_flow() {
    assert_eq!(
        k::cl_col_measure(b"xs", b"xssm", &[2, 1, 4, 0], 7, true, true).unwrap(),
        3
    );
    assert_eq!(k::cl_col_alias(b"xs", b"xs", true, 7).unwrap(), 2);
    assert_eq!(
        k::cl_col_normalize(false, 2, 1, 0, 1f64.to_bits()).unwrap(),
        0x13f800000
    );
    assert_eq!(k::cl_col_margin(0, (-1f64).to_bits()).unwrap(), 1);
    assert_eq!(k::cl_col_margin_claim(b"margin", 0, 0).unwrap(), 17);
    let mut modes = [0; 3];
    assert_eq!(k::cl_col_mode(&mut modes, true, false, 0).unwrap(), 0);
    assert_eq!(k::cl_col_mode(&mut modes, false, true, 0).unwrap(), 1);
    assert_eq!(k::cl_col_inset_value(4, b"10%").unwrap(), 1);
    assert_eq!(
        k::cl_col_reach(b"-1px", true, true, &mut [0; 4]).unwrap(),
        3
    );
    assert!(k::cl_bind_keep_mounted(true, 2).unwrap());
    assert_eq!(k::cl_check_reveal(&[0, 28], true).unwrap(), 1);
    assert_eq!(k::cl_col_nesting(&[0, 0, 1], &[], false).unwrap(), 3);
}
#[test]
fn served_fields() {
    assert!(k::cl_origin_serves(b"items", b"items").unwrap());
    assert_eq!(k::cl_col_served(0, 0, 1, &[], &[]).unwrap(), 1);
    assert_eq!(k::cl_col_mapping(&[3], &[7, 1], 3, &mut [0; 3]).unwrap(), 1);
    assert_eq!(
        k::cl_col_paths(b"", &[1], &mut [], &mut [], &mut []).unwrap(),
        u32::MAX
    );
    assert!(k::cl_origin_set_paging(&mut [0; 6], 1).unwrap());
    assert_eq!(k::cl_col_row_field(4, 2, true).unwrap(), 258);
}
