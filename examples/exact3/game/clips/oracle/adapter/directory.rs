use crate::laser_lane as k;

// The resource keeps the buffers alive. K determines their order, which
// pair conflicts, and the mapping to the original opaque payloads.
struct Directory {
    rows: Vec<k::GcxNamed>,
    pool: Vec<u8>,
}

fn directory<T>(
    what: &'static str, kind: &'static str, values: &mut Vec<T>, name: impl Fn(&T) -> &str,
) -> Result<Directory, ClipError> {
    let mut pool = Vec::new();
    let mut rows = Vec::with_capacity(values.len());
    for (ordinal, value) in values.iter().enumerate() {
        let bytes = name(value).as_bytes();
        rows.push(k::GcxNamed {
            id: k::gcx_id(bytes).unwrap(),
            ordinal: u32::try_from(ordinal).expect("directory ordinal"),
            start: u32::try_from(pool.len()).expect("name pool offset"),
            size: u32::try_from(bytes.len()).expect("name size"),
        });
        pool.extend_from_slice(bytes);
    }
    let right = k::gcx_directory(&mut rows, &pool).unwrap() as usize;
    if right != rows.len() {
        let row = &rows[right - 1];
        let a = name(&values[row.ordinal as usize]);
        let b = name(&values[rows[right].ordinal as usize]);
        return Err(ClipError(if k::gcx_duplicate(&rows, &pool, right as u32).unwrap() {
            no::duplicate(what, a.to_owned())
        } else {
            no::collision(what, a.to_owned(), b.to_owned(), kind, row.id)
        }));
    }
    let mut payloads: Vec<_> = values.drain(..).map(Some).collect();
    values.extend(rows.iter().map(|r| payloads[r.ordinal as usize].take().unwrap()));
    Ok(Directory { rows, pool })
}
