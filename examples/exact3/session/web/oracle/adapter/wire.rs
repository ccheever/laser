fn sw_line(kind: u32, flag: bool, id: u64, name: &str, revision: &str, url: Option<&str>) -> Vec<u8> {
    let capacity = 128 + 6 * (name.len() + revision.len() + url.unwrap_or_default().len());
    let mut dst = vec![0; capacity];
    let n = k::sw_command(kind, flag, id, name.as_bytes(), revision.as_bytes(),
        url.unwrap_or_default().as_bytes(), url.is_some(), &mut dst).unwrap();
    assert!(n > 0);
    dst.truncate(n as usize);
    dst
}

fn sw_write(stream: &mut ChildStdin, line: &[u8]) -> std::io::Result<()> {
    stream.write_all(line)?;
    stream.flush()
}
