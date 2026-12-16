fn edit_styles(property: &str) -> Option<Vec<exact_kernel_style::StyleId>> {
    edit_style_rows(property, None)
}

fn edit_style_rows(
    property: &str,
    offer: Option<bool>,
) -> Option<Vec<exact_kernel_style::StyleId>> {
    let mut dst = vec![0; 4];
    loop {
        let n = match offer {
            None => k::ses_edit_styles(property.as_bytes(), &mut dst),
            Some(setting) => k::ses_edit_offer(property.as_bytes(), setting, &mut dst),
        }
        .unwrap();
        if n == -1 {
            assert!(dst.len() < u32::MAX as usize);
            dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize), 0);
            continue;
        }
        if n == 0 {
            return None;
        }
        dst.truncate(n.try_into().unwrap());
        return Some(
            dst.into_iter()
                .map(|bit| exact_kernel_style::StyleId::from_bit(bit).unwrap())
                .collect(),
        );
    }
}

fn literal(
    property: &str,
    rows: &[exact_kernel_style::StyleId],
    value: &str,
) -> Result<String, Refusal> {
    let mut capacity = 32usize;
    let limit = u32::MAX as usize;
    let bits: Vec<u32> = rows.iter().map(|row| row.bit()).collect();
    let mut dst = vec![0; 128];
    let mut css = 0;
    loop {
        let words = |width| capacity.saturating_mul(width).min(limit);
        let code = k::ses_edit_format(
            property.as_bytes(),
            value.as_bytes(),
            &bits,
            css,
            &mut vec![0; words(4)],
            &mut vec![0; words(11)],
            &mut vec![0; words(7)],
            &mut vec![0; words(4)],
            &mut vec![0; capacity],
            &mut dst,
        )
        .unwrap();
        match code {
            -1 => {
                assert!(dst.len() < limit);
                dst.resize(dst.len().saturating_mul(2).min(limit), 0);
            }
            -2 => {
                assert!(capacity < limit);
                capacity = capacity.saturating_mul(2).min(limit);
            }
            -3 => {
                assert_eq!(css, 0);
                css = if style_text(value, rows) { 1 } else { 2 };
            }
            n if n >= 0 => {
                dst.truncate(n as u32 as usize);
                let text = String::from_utf8(dst).unwrap();
                return if n >> 32 == 0 {
                    Ok(text)
                } else {
                    Err(Refusal::Type(text))
                };
            }
            _ => unreachable!(),
        }
    }
}

pub(crate) fn valid_offer(property: &str, value: &StyleChange) -> bool {
    let input = match value {
        StyleChange::Set(s) => Some(s.as_str()),
        StyleChange::Remove => None,
    };
    edit_style_rows(property, Some(input.is_some()))
        .is_some_and(|rows| literal(property, &rows, input.unwrap()).is_ok())
}
