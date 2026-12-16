fn style_text(text: &str, rows: &[exact_kernel_style::StyleId]) -> bool {
    use exact_kernel_style::{style::metrics, StyleProps, StyleValue};
    let mut style = StyleProps::default();
    let mut job = [0; 10];
    let mut accepted = false;
    let mut effective = "";
    let bits = rows.iter().map(|r| r.bit() as u32).collect::<Vec<_>>();
    loop {
        let action = k::ses_edit_css(
            text.as_bytes(),
            effective.as_bytes(),
            &bits,
            accepted,
            &mut job,
        )
        .unwrap();
        let value = &text[job[7] as usize..job[8] as usize];
        match action {
            0 => return false,
            1 => effective = metrics::text(value).unwrap_or(value),
            2 => {
                accepted = style
                    .set_dynamic(rows[job[6] as usize], &StyleValue::Text(value.into()))
                    .is_ok()
            }
            3 => return true,
            _ => unreachable!(),
        }
    }
}
