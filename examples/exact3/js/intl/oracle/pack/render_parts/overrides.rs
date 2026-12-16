// Numeric field overrides (Roman years, Hanidays days of month) that the
// default sample never carries, patched into the English medium pattern.
// Included by render.rs.
fn numeric_overrides(blob: &[u8]) {
    // Supply a valid Roman year override on the English medium pattern.
    // This field encoding is absent from the default ten-locale sample.
    let mut roman = blob.to_vec();
    let field = b"\x80\x20\x03\0\0 \x80\x40\x01\0\0,\0\0 \x80\x10\x01";
    let pos = roman.windows(field.len()).position(|v| v == field).unwrap();
    roman[pos + field.len() - 1] = 20;
    let mut styled = IntlCatalogue::from_postcard(&roman).unwrap();
    start("calendar_roman");
    writer();
    for (year, epoch) in [
        (1970, 0),
        (2024, 1704067200000),
        (4000, 64060588800000),
        (5000, 95617584000000),
    ] {
        let output = styled
            .format_datetime("en", &DateTimeOptions::default(), epoch)
            .unwrap();
        let text = output.strip_prefix("Jan 1, ").unwrap();
        if year == 1970 {
            assert_eq!(text, "mcmlxx");
        }
        println!("\tif true:\n\t\tvar w=IntlCursor(at: 0, err: 0)");
        println!("\t\tif not intl_numeric_override(value: {year}, code: 20, edit dst: dst.as_mut_slice(), edit w:): return false");
        println!(
            "\t\tif w.at!={} or not dst.as_slice().eq_at(0, {}): return false",
            text.len(),
            lit(text.as_bytes())
        );
    }
    println!("\treturn true");
    // The Hanidays override on the day of month, through day 31.
    let mut hani = blob.to_vec();
    hani[pos + 8] = 18;
    let mut styled = IntlCatalogue::from_postcard(&hani).unwrap();
    start("calendar_hanidays");
    writer();
    for day in [1i64, 10, 20, 21, 30, 31] {
        let output = styled
            .format_datetime("en", &DateTimeOptions::default(), 1704067200000 + (day - 1) * 86400000)
            .unwrap();
        let text = output.strip_prefix("Jan ").unwrap().strip_suffix(", 2024").unwrap();
        println!("\tif true:\n\t\tvar w=IntlCursor(at: 0, err: 0)");
        println!("\t\tif not intl_numeric_override(value: {day}, code: 18, edit dst: dst.as_mut_slice(), edit w:): return false");
        println!(
            "\t\tif w.at!={} or not dst.as_slice().eq_at(0, {}): return false",
            text.len(),
            lit(text.as_bytes())
        );
    }
    println!("\treturn true");
}
