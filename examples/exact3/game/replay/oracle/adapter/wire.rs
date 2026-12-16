pub(crate) fn parts(source: &[u8]) -> Result<Vec<Part>, Error> {
    let (parts, _) = parts_with(source, &CodecOptions::default())?;
    Ok(parts
        .into_iter()
        .map(|p| Part {
            tag: p.tag,
            required: p.required,
            bytes: p.bytes.to_vec(),
        })
        .collect())
}

struct WirePart<'a> {
    tag: u16,
    required: bool,
    bytes: &'a [u8],
}
type HeaderSpans = [grbindings::ffi::GrHeaderSpan; 14];

fn check_part(part: &grbindings::ffi::GrSpan, length: usize) -> Result<(), Error> {
    use data::DecodeError;
    let offset = part.at as usize;
    match part.code {
        900 => Err(refusal::capsule_size(length, MAX_CAPSULE_BYTES)),
        901 => Err(malformed(match part.detail {
            0 => DecodeError::End { at: offset },
            1 => DecodeError::Invalid {
                at: offset,
                what: "a bool",
            },
            2 => DecodeError::Invalid {
                at: offset,
                what: "the end of the value",
            },
            3 => DecodeError::Invalid {
                at: offset,
                what: "a length within the bytes",
            },
            _ => unreachable!(),
        })),
        902 => Err(refusal::format()),
        903 => Err(refusal::suffix()),
        904 => Err(refusal::end_digest()),
        0 => Ok(()),
        _ => unreachable!(),
    }
}

fn parts_with<'a>(
    source: &'a [u8],
    _options: &CodecOptions,
) -> Result<(Vec<WirePart<'a>>, HeaderSpans), Error> {
    if grbindings::ffi::gr_binary_gate(source.len() as u64).unwrap() != 0 {
        return Err(refusal::capsule_size(source.len(), MAX_CAPSULE_BYTES));
    }
    let suffix = crate::fault!(_options, TrailingParts);
    let unchecked = crate::fault!(_options, IgnoreDigest);
    let magic = grbindings::ffi::gr_next(source, 0, suffix, unchecked).unwrap();
    check_part(&magic, source.len())?;
    let mut at = magic.end;
    let mut rows = [grbindings::ffi::GrSpan::default(); 32];
    let mut headers = HeaderSpans::default();
    let mut out = Vec::new();
    while (at as usize) < source.len() {
        let page =
            grbindings::ffi::gr_part_rows(source, at, suffix, unchecked, &mut rows, &mut headers)
                .unwrap();
        for p in &rows[..page.used as usize] {
            check_part(p, source.len())?;
            out.push(WirePart {
                tag: p.tag as u16,
                required: p.required != 0,
                bytes: &source[p.body as usize..p.end as usize],
            });
        }
        assert!(page.next > at);
        at = page.next;
    }
    Ok((out, headers))
}
