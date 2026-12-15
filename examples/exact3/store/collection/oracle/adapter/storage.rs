fn checked_value(
    info: &[u32],
    collection: &Collection<'_>,
    key: &[u8],
    value: Option<Vec<u8>>,
    mut fields: Option<&mut exact_collection_api::Values>,
) -> Result<Option<PrimaryRecord>, Refusal> {
    let heap = checked_heap(info, collection, key, value, fields)?;
    Ok(heap.map(|h| RecordView(&h).record()))
}
pub(crate) fn checked_heap(
    info: &[u32],
    collection: &Collection<'_>,
    key: &[u8],
    value: Option<Vec<u8>>,
    mut fields: Option<&mut exact_collection_api::Values>,
) -> Result<Option<Vec<u64>>, Refusal> {
    let marked = marker(collection).is_some();
    let mut heap = vec![0; 192 + info.len() * 2 + value.as_ref().map_or(0, |v| v.len() / 8)];
    let mut part = None;
    let mut requested = false;
    loop {
        let mut status = 0;
        if let Some(bytes) = value.as_ref() {
            status = col_boundary::col_primary_decode(bytes, marked, &mut heap).unwrap();
            if status == 0 {
                status = col_boundary::col_check_record(&info, key, &mut heap).unwrap();
            }
        }
        if status == 0 && marked {
            if let Some(values) = fields.as_mut() {
                if !requested {
                    part = values.next();
                    requested = true;
                }
                let data = part.as_ref().and_then(|v| v.as_deref());
                status = col_boundary::col_record_fill(
                    &info,
                    value.is_some(),
                    part.is_some(),
                    data.is_some(),
                    data.unwrap_or_default(),
                    &mut heap,
                )
                .unwrap();
            }
        }
        match status {
            0 => {
                let present = value.is_some();
                drop(value);
                drop(part);
                return Ok(present.then_some(heap));
            }
            13 => heap.resize(heap.len() * 2, 0),
            9 => return Err(Refusal::SchemaChanged),
            _ => return Err(Refusal::DamagedStore),
        }
    }
}
pub(crate) fn read_row(
    collection: &Collection<'_>,
    key: &[u8],
    values: &mut exact_collection_api::Values,
) -> Result<Option<PrimaryRecord>, Refusal> {
    let first = values.next().ok_or(Refusal::DamagedStore)?;
    checked_value(&spec(collection), collection, key, first, Some(values))
}
pub(crate) fn read_projected(
    info: &[u32],
    collection: &Collection<'_>,
    key: &[u8],
    values: &mut exact_collection_api::Values,
) -> Result<Option<PrimaryRecord>, Refusal> {
    let first = values.next().ok_or(Refusal::DamagedStore)?;
    checked_value(info, collection, key, first, Some(values))
}
pub(crate) fn read_primary(
    collection: &Collection<'_>,
    key: &[u8],
    value: Option<Vec<u8>>,
) -> Result<Option<PrimaryRecord>, Refusal> {
    checked_value(&spec(collection), collection, key, value, None)
}
pub(crate) fn read_head(value: Option<Vec<u8>>) -> Result<u64, Refusal> {
    let mut seq = [0];
    col_boundary::col_head(
        value.is_some(),
        value.as_deref().unwrap_or_default(),
        &mut seq,
    )
    .unwrap()
    .then_some(seq[0])
    .ok_or(Refusal::DamagedStore)
}

pub(crate) fn primary_from_position(
    collection: &Collection<'_>,
    position: &[u8],
) -> Result<Vec<u8>, Refusal> {
    projected_key(&spec(collection), position)
}
pub(crate) fn projected_key(info: &[u32], position: &[u8]) -> Result<Vec<u8>, Refusal> {
    let mut h = vec![0; 64 + info.len() * 3];
    let mut dst = vec![0; position.len() + 7];
    let n = col_boundary::col_position_parts(&info, position, true, &mut h, &mut dst).unwrap();
    if n == 0 {
        return Err(Refusal::DamagedStore);
    }
    dst.truncate(n as usize);
    Ok(dst)
}
pub(crate) fn decode_cut(
    collection: &Collection<'_>,
    prefix: &[Value],
    cut: &[u8],
) -> Result<Cut, Refusal> {
    let info = spec(collection);
    let mut h = vec![0; 64 + info.len() * 6 + cut.len()];
    let mut plain = vec![0; cut.len()];
    match col_boundary::col_position_parts(&info, cut, false, &mut h, &mut plain).unwrap() {
        1 => Ok(Cut::Low),
        2 => Ok(Cut::High),
        code @ (3 | 4) => {
            let mut order = prefix.to_vec();
            order.extend(RecordView(&h).values(h[5]));
            let key = RecordView(&h).values(h[6]);
            let position = Position { order, key };
            Ok(if code == 3 {
                Cut::Before(position)
            } else {
                Cut::After(position)
            })
        }
        _ => Err(Refusal::DamagedStore),
    }
}
pub(crate) fn visit_order(
    store: &impl Store,
    range: Range<'_>,
    mut visit: impl FnMut(&[u8]) -> Result<(), Refusal>,
) -> Result<(), Refusal> {
    let mut nested = Ok(());
    let outer = store
        .range(range, &mut |key, value| {
            nested = if u32::try_from(value.len())
                .is_ok_and(|n| col_boundary::col_order_visit(n).unwrap())
            {
                visit(key)
            } else {
                Err(Refusal::DamagedStore)
            };
            nested.is_ok()
        })
        .map_err(crate::store_refusal);
    match col_boundary::col_order_result(
        matches!(nested, Err(Refusal::HostFailure)),
        outer.is_err(),
    )
    .unwrap()
    {
        1 => nested,
        _ => outer,
    }
}
fn database_key(
    collection: &Collection<'_>,
    order: Option<&[Value]>,
    primary: &[Value],
    generation: u64,
) -> Result<Vec<u8>, Refusal> {
    let mut loan = RecordLoan::default();
    if let Some(values) = order {
        loan.values(values);
    }
    loan.values(primary);
    let info = spec(collection);
    let mut dst = [0; 1024];
    let mut stack = [0; 1536];
    let mut overflow;
    let needed = 640 + info.len() * 3 + loan.meta.len() * 4 + loan.bytes.len() / 8;
    let mut h = if needed <= stack.len() {
        &mut stack[..]
    } else {
        overflow = vec![0; needed];
        &mut overflow[..]
    };
    let n = col_boundary::col_database_key(
        &info,
        &loan.meta,
        &loan.bytes,
        order.is_some(),
        generation,
        &mut h,
        &mut dst,
    )
    .unwrap();
    if n == 0 {
        return Err(Refusal::WrongKey);
    }
    Ok(dst[..n as usize].to_vec())
}

fn stream_key(collection: &Collection<'_>, key: &[Value]) -> Result<Vec<u8>, Refusal> {
    let mut buf = [0; 256];
    let mut len = 0;
    emit_spec(std::slice::from_ref(collection), &[], |x| {
        if let Some(v) = buf.get_mut(len) {
            *v = x
        }
        len += 1
    });
    let more;
    let info = if len <= buf.len() {
        &buf[..len]
    } else {
        more = spec(collection);
        &more[..]
    };
    let mut dst = [0; 1024];
    let mut stack = [0; 1536];
    let mut overflow;
    let needed = 512 + 3 * len;
    let h = if needed <= stack.len() {
        &mut stack[..]
    } else {
        overflow = vec![0; needed];
        &mut overflow[..]
    };
    if !col_boundary::col_primary_begin(
        info,
        u32::try_from(key.len()).map_err(|_| Refusal::WrongKey)?,
        h,
        &mut dst,
    )
    .unwrap()
    {
        return Err(Refusal::WrongKey);
    }
    for value in key {
        let (tag, bits, data): (u32, u64, &[u8]) = match value {
            Value::Null => (0, 0, &[]),
            Value::Unsigned(n) => (1, *n, &[]),
            Value::Signed(n) => (2, *n as u64, &[]),
            Value::Number(n) => (3, n.to_bits(), &[]),
            Value::Boolean(n) => (4, *n as u64, &[]),
            Value::Text(s) => (5, 0, s.as_bytes()),
            Value::Bytes(v) => (6, 0, v),
        };
        if !col_boundary::col_primary_push(h, tag, bits, data, &mut dst).unwrap() {
            return Err(Refusal::WrongKey);
        }
    }
    Ok(dst[..h[7] as usize].to_vec())
}
