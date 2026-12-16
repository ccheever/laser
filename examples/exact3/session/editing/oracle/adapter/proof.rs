fn proves_edit(
    original: &str,
    candidate: &str,
    cut: &Range<usize>,
    file: &mut File,
    head: Span,
    property: &str,
    literal: Option<&str>,
) -> bool {
    let next = k::ses_edit_proof(
        0,
        original.as_bytes(),
        candidate.as_bytes(),
        literal.unwrap_or_default().as_bytes(),
        literal.is_some(),
        false,
        cut.start.try_into().unwrap(),
        cut.end.try_into().unwrap(),
    )
    .unwrap();
    proof_requests(next, file, candidate, head, property, literal)
}

fn same_except_property(
    before: &mut File,
    text: &str,
    head: Span,
    property: &str,
    literal: Option<&str>,
) -> bool {
    proof_requests(1, before, text, head, property, literal)
}

fn proof_requests(
    mut op: u32,
    before: &mut File,
    text: &str,
    head: Span,
    property: &str,
    literal: Option<&str>,
) -> bool {
    let mut candidate = None;
    loop {
        let mut range = 0..0;
        let present = match op {
            0 => return false,
            1 => {
                candidate = contract_syntax::parse(text).ok();
                candidate.is_some()
            }
            2 => {
                let at = remove(candidate.as_mut().unwrap(), head, property);
                if let Some((first, last)) = at {
                    range = byte_range(text, first, last);
                }
                at.is_some()
            }
            3 => remove(before, head, property).is_some(),
            4 => {
                let after = candidate.as_mut().unwrap();
                for file in [&mut *before, &mut *after] {
                    file.names = Default::default();
                    file.visit_spans(&mut |span| *span = Span::default());
                }
                let left = edit_structure::Image::read(before);
                let right = edit_structure::Image::read(after);
                k::ses_edit_structure(&left.words, &left.bytes, &right.words, &right.bytes).unwrap()
            }
            5 => return true,
            _ => unreachable!(),
        };
        op = k::ses_edit_proof(
            op,
            &[],
            text.as_bytes(),
            literal.unwrap_or_default().as_bytes(),
            literal.is_some(),
            present,
            range.start.try_into().unwrap(),
            range.end.try_into().unwrap(),
        )
        .unwrap();
    }
}
