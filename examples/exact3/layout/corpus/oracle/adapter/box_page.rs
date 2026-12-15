use crate::lc as k;
use std::{
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

pub fn page(markup: &str, before_read: &str) -> String {
    let cap = k::lc_box_page_size(
        markup.len().try_into().unwrap(),
        before_read.len().try_into().unwrap(),
    )
    .unwrap();
    let mut result = vec![0; cap.try_into().unwrap()];
    let n = k::lc_box_page_page(markup.as_bytes(), before_read.as_bytes(), &mut result).unwrap();
    assert_eq!(n, cap as i64);
    eprintln!("lc K page {n}");
    String::from_utf8(result).unwrap()
}

pub fn read(page: &str) -> Vec<[i32; 6]> {
    let runner = Path::new(env!("CARGO_MANIFEST_DIR")).join("../parity/browser-page.mjs");
    let child = Command::new("bun")
        .arg(runner)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn();
    assert_eq!(
        k::lc_box_page_next(0, child.is_ok()).unwrap(),
        1,
        "browser spawn failed"
    );
    let mut child = child.unwrap();
    let write = child.stdin.take().unwrap().write_all(page.as_bytes());
    let state = k::lc_box_page_next(1, write.is_ok()).unwrap();
    let output = child.wait_with_output();
    assert_eq!(
        k::lc_box_page_next(state, output.as_ref().is_ok_and(|o| o.status.success())).unwrap(),
        3,
        "pinned browser failed"
    );
    let data = output.unwrap().stdout;
    let mut words = vec![0; data.len()];
    let rows = usize::try_from(k::lc_box_page_read(&data, &mut words).unwrap())
        .expect("invalid browser rows");
    words[..rows * 6]
        .chunks_exact(6)
        .map(|x| x.try_into().unwrap())
        .collect()
}
