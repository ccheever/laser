pub(super) fn decode(r: &mut Reader<'_>, row: StyleId) -> Result<Comparison, DecodeError> {
    // Only borrow the next field. Tag 9 is bounded by the style string
    // limit, and 2,112 nodes occupy less than this window as well.
    let s = r.clone().bytes(r.remaining().min(16_777_221))?;
    let mut detail = [0; 2];
    let status = laser_style::ks_calc_entry(s, &mut detail).unwrap();
    r.bytes(status as u32 as usize)?;
    let invalid = DecodeError::InvalidComparison;
    match status >> 32 {
        0 => checked_tree(r, 0).map(Comparison::intern),
        1 => {
            let text = std::str::from_utf8(&s[5..status as u32 as usize]).unwrap();
            let tag = laser_style::ks_calc_request(text.as_bytes(), row as u32, false, &mut [0; 3])
                .unwrap();
            if tag != 1 {
                return Err(invalid);
            }
            let value = crate::StyleValue::Text(text.into()).dimension(row, row.admits_auto());
            if let Ok(crate::Dimension::Compare(c)) = value {
                if laser_style::ks_calc_text_accept(text.as_bytes(), &c.0.key, row as u32).unwrap()
                {
                    return Ok(c);
                }
            }
            Err(invalid)
        }
        2 => Err(DecodeError::Truncated {
            needed: detail[0] as usize,
            available: detail[1] as usize,
        }),
        3 => Err(DecodeError::StringTooLong(detail[0])),
        4 => Err(DecodeError::InvalidUtf8),
        _ => unreachable!(),
    }
}

pub(super) fn checked_tree(r: &mut Reader<'_>, mode: u32) -> Result<Node, DecodeError> {
    let source = r.clone().bytes(r.remaining().min(MAX_NODES * 10))?;
    let mut cap = 128;
    loop {
        let mut tree = vec![0; cap];
        let result = laser_style::ks_calc_wire_tree(
            source,
            mode,
            super::env::linked(),
            &mut tree,
            &mut vec![0; cap / 2],
            &mut vec![0; cap * 4 + 4],
            &mut vec![0; cap],
            &mut vec![0; cap],
            &mut vec![0; cap],
        )
        .unwrap();
        let size = (result >> 32) as u32;
        if size == u32::MAX {
            cap = super::bridge::grow(cap);
            continue;
        }
        r.bytes(result as u32 as usize)?;
        return match size {
            0 => Err(DecodeError::InvalidComparison),
            0xfffffffe => Err(DecodeError::InvalidRelativeLength),
            _ => Ok(super::bridge::unpack(
                &mut tree[..2 * size as usize].chunks_exact(2),
            )),
        };
    }
}

pub(super) fn within_author_limits(tree: &Node) -> bool {
    super::bridge::limits(tree)
}
