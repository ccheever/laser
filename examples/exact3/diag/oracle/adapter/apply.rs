use crate::{encode, part, run, take, text};
fn read_num(data: &mut &[u8]) -> usize {
    text(data).parse().unwrap()
}
fn plans(data: &[u8]) -> Result<Vec<PlannedFile>, Vec<EditError>> {
    let mut cursor = data;
    let mut planned = vec![];
    let mut errors = vec![];
    while let Some((&tag, rest)) = cursor.split_first() {
        cursor = rest;
        let file = text(&mut cursor);
        match tag {
            b'P' => planned.push(PlannedFile {
                file,
                before: text(&mut cursor),
                after: text(&mut cursor),
                bytes: take(&mut cursor).to_owned(),
            }),
            b'S' => errors.push(EditError::Stale {
                file,
                expected: text(&mut cursor),
                actual: text(&mut cursor),
            }),
            b'U' => errors.push(EditError::Unreadable {
                file,
                error: text(&mut cursor),
            }),
            b'R' => errors.push(EditError::OutOfRange {
                file,
                start: read_num(&mut cursor),
                end: read_num(&mut cursor),
                len: read_num(&mut cursor),
            }),
            b'O' => errors.push(EditError::Overlap {
                file,
                first: (read_num(&mut cursor), read_num(&mut cursor)),
                second: (read_num(&mut cursor), read_num(&mut cursor)),
            }),
            _ => panic!("unknown plan tag"),
        }
    }
    if errors.is_empty() {
        Ok(planned)
    } else {
        assert!(planned.is_empty());
        Err(errors)
    }
}
pub fn plan_edits<E: std::fmt::Display>(
    edits: &[&FileEdit],
    mut read: impl FnMut(&str) -> Result<Vec<u8>, E>,
) -> Result<Vec<PlannedFile>, Vec<EditError>> {
    let args = encode(edits);
    let requests = run(12, &args, &[]).unwrap();
    let mut paths = requests.as_slice();
    let mut input = vec![];
    while !paths.is_empty() {
        let file = text(&mut paths);
        part(&mut input, file.as_bytes());
        let result = read(&file);
        input.push(result.is_err() as u8);
        part(
            &mut input,
            &result.unwrap_or_else(|e| e.to_string().into_bytes()),
        )
    }
    plans(&run(4, &args, &input).unwrap())
}
pub fn plan_file(
    file: &str,
    bytes: &[u8],
    edits: &[&FileEdit],
) -> Result<PlannedFile, Vec<EditError>> {
    let mut data = vec![];
    part(&mut data, file.as_bytes());
    data.extend(bytes);
    Ok(plans(&run(13, &encode(edits), &data).unwrap())?
        .pop()
        .unwrap())
}
