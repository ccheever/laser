/// Normalize the merged syntax tree.
pub fn normalize_merged(file: &mut File) -> Result<(), SyntaxError> {
    let mut w = Input::default();
    file.write(&mut w);
    let (d, stats) = invoke(&w)?;
    let mut result = File::read(&d, stats[5].into());
    std::mem::swap(&mut file.names.vnext, &mut result.names.vnext);
    std::mem::swap(&mut file.names, &mut result.names);
    *file = result;
    match Option::<SyntaxError>::read(&d, stats[6].into()) {
        Some(e) => Err(e),
        None => Ok(()),
    }
}
