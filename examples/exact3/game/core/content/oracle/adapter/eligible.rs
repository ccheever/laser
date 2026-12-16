fn eligible(listed: &[Entry]) -> Result<(), String> {
    use crate::content_k as k;
    let mut words = Vec::new();
    let mut text = Vec::new();
    for (i, (role, shape, _, path, _)) in listed[2..].iter().enumerate() {
        let at = words.len();
        words.resize(at + 4, 0);
        let start = text.len().try_into().unwrap();
        text.extend_from_slice(path.as_bytes());
        if !k::gc_content_list_entry(
            &mut words[at..],
            *role as u32,
            matches!(shape(), Shape::Record(_)),
            start,
            path.len().try_into().unwrap(),
            i.try_into().unwrap(),
        )
        .unwrap()
        {
            break;
        }
    }
    let mut error = vec![0; text.len() + 192];
    let n = k::gc_content_eligible(&words, &text, &mut error).unwrap();
    if n == 0 {
        return Ok(());
    }
    assert_ne!(n, u32::MAX);
    error.truncate(n as usize);
    Err(String::from_utf8(error).unwrap())
}
