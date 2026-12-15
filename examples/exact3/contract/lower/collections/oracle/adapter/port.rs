fn declarations(file: &contract_syntax::File) -> Vec<u32> {
    file.collections()
        .iter()
        .take(2)
        .flat_map(|d| {
            let s = d.span;
            [
                u32::from(d.served.is_some()),
                s.source_id,
                s.line,
                s.col,
                s.end_col,
                0,
            ]
        })
        .collect()
}

pub(super) fn selected(
    file: &contract_syntax::File,
) -> Result<Option<&contract_syntax::CollectionDecl>, LowerError> {
    match cl_ffi::cl_origin_new(&declarations(file)).unwrap() {
        0 => Ok(None),
        1 => Ok(file.collections().first()),
        2 | 3 => Err(check_collection_port(file).unwrap_err()),
        _ => unreachable!(),
    }
}

/// Check whether this target can publish the declared collection.
pub fn check_collection_port(file: &contract_syntax::File) -> Result<(), LowerError> {
    let inputs = file.collections();
    let name = |i: usize| inputs.get(i).map_or(&[][..], |d| d.name.as_bytes());
    let mut data = vec![0; 128 + name(0).len() + name(1).len()];
    let mut row = [0; 9];
    match cl_ffi::cl_check_collection_port(
        &declarations(file),
        name(0),
        name(1),
        &mut data,
        &mut row,
    )
    .unwrap()
    {
        0 => Ok(()),
        1 => {
            let id = match &data[..row[1] as usize] {
                b"lower-collection-port" => "lower-collection-port",
                b"type-collection-count" => "type-collection-count",
                b"lower-collection-source" => "lower-collection-source",
                _ => unreachable!(),
            };
            let span = inputs
                .iter()
                .map(|d| d.span)
                .find(|s| [s.source_id, s.line, s.col, s.end_col] == row[4..8])
                .unwrap();
            let message =
                String::from_utf8(data[row[2] as usize..row[3] as usize].to_vec()).unwrap();
            Err(LowerError { id, message, span })
        }
        _ => unreachable!(),
    }
}
