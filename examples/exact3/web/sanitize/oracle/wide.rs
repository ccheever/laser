// Repetition vectors keep the actual 64-bit ABI boundary in the check.
fn wide() {
    let n = u32::MAX as usize + 2;
    let input = "a".repeat(n);
    let tag = std::panic::catch_unwind(|| adapter::admit_dynamic_svg_tag(&input, 0));
    let css = std::panic::catch_unwind(|| adapter::admit_dynamic_css_value(&input));
    assert_eq!(tag.unwrap().map_err(|e| e as u32),
               rust::admit_dynamic_svg_tag(&input, 0).map_err(|e| e as u32));
    assert_eq!(css.unwrap().map_err(|e| e as u32),
               rust::admit_dynamic_css_value(&input).map_err(|e| e as u32));
    println!("{n}");
}
