pub fn id(corpus: crate::ranges::Corpus) -> u32 {
    crate::ranges::CORPORA
        .iter()
        .position(|&c| c == corpus)
        .unwrap() as u32
}
pub fn header(corpus: crate::ranges::Corpus, set: crate::ranges::Set, generation: &str) -> String {
    let mut dst = vec![0; generation.len() + 512];
    let n = k::lc_captures_header(id(corpus), set as u32, generation.as_bytes(), &mut dst).unwrap();
    dst.truncate(usize::try_from(n).unwrap());
    String::from_utf8(dst).unwrap()
}
pub fn pair<'a>(
    corpus: crate::ranges::Corpus,
    dev: &'a str,
    held: &'a str,
) -> Result<(&'a str, &'a str), String> {
    let mut identity = [0u8; 32];
    let mut offsets = [0; 2];
    let n = k::lc_captures_pair(
        id(corpus),
        dev.as_bytes(),
        held.as_bytes(),
        &mut vec![0; dev.len() + held.len()],
        &mut identity,
        &mut offsets,
    )
    .unwrap();
    if n == -3 {
        return Err("a capture file needs a header".into());
    }
    if matches!(n, -4 | -5) {
        let set = crate::ranges::Set::BOTH[(-4 - n) as usize];
        let value = std::str::from_utf8(&identity).unwrap();
        return Err(format!(
            "the {} captures are not of generation {value} with the other set; recapture both",
            set.name()
        ));
    }
    assert_eq!(n, 0);
    Ok((&dev[offsets[0] as usize..], &held[offsets[1] as usize..]))
}

pub fn data_path(root: &str, name: &str) -> std::path::PathBuf {
    let mut dst = vec![0; root.len() + name.len() + 6];
    let n = k::lc_captures_data_path(root.as_bytes(), name.as_bytes(), &mut dst).unwrap();
    dst.truncate(usize::try_from(n).unwrap());
    String::from_utf8(dst).unwrap().into()
}
pub fn path(
    root: &str,
    corpus: crate::ranges::Corpus,
    set: crate::ranges::Set,
) -> std::path::PathBuf {
    let mut dst = vec![0; root.len() + 72];
    let n = k::lc_captures_path(root.as_bytes(), id(corpus), set as u32, &mut dst).unwrap();
    dst.truncate(usize::try_from(n).unwrap());
    String::from_utf8(dst).unwrap().into()
}

pub fn rotation() -> Result<u64, String> {
    let value = std::env::var("EXACT_CORPUS_ROTATION").unwrap_or_default();
    let time = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let mut dst = [0];
    if !k::lc_captures_rotation(
        value.as_bytes(),
        time.as_ref().map_or(0, |t| t.as_secs()),
        &mut dst,
    )
    .unwrap()
    {
        return Err(
            "Set EXACT_CORPUS_ROTATION to a number or `hour` (the hourly row supplies `hour`)"
                .into(),
        );
    }
    if value == "hour" {
        time.map_err(|e| e.to_string())?;
    }
    println!("recapture rotation {}", dst[0]);
    Ok(dst[0])
}
