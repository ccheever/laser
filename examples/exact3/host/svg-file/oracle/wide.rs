
// Appended to the private css module in both test copies.
#[test]
fn wide_bounds() {
    let wide = u32::MAX as usize + 1;
    let mut sheet = Sheet::default();
    sheet.bounds = Bounds {bytes:wide,rules:wide,declarations:wide,nesting:wide};
    sheet.parse("rect{fill:red}", &mut vec![]).unwrap();
    let mut budget = usize::MAX;
    let hits = sheet.matching("rect", None, &[], &mut budget).unwrap();
    assert_eq!(sheet.winners(&hits), vec![("fill","red")]);
    assert_eq!(budget, usize::MAX - 2);
}
