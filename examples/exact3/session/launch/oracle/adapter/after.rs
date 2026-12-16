pub fn after_close<T>(
    run: Result<T, String>,
    closed: Result<api::Ended, String>,
) -> Result<(T, Vec<String>), String> {
    let empty = api::Ended::default();
    let left = closed.as_ref().unwrap_or(&empty);
    let input = k::SesLaunchEnd {
        unsaved: left.unsaved as u64,
        refused: left.refused as u64,
        unconfirmed: left.unconfirmed as u64,
        within: left.within_ms,
        replies: left.unstored_replies as u64,
        store: left.store_close.is_some() as u32,
    };
    let why = left.store_close.as_deref().unwrap_or("").as_bytes();
    let render = |dst: &mut [u8]| {
        k::ses_after_close(run.is_ok(), closed.is_ok(), &input, why, dst).unwrap()
    };
    let size = render(&mut []);
    let mut bytes = vec![0; usize::try_from(size.size).unwrap()];
    let answer = render(&mut bytes);
    assert_eq!(answer, size);
    match answer.tag {
        1 => Err(run.err().unwrap()),
        2 => Err(closed.err().unwrap()),
        3 => Err(String::from_utf8(bytes).unwrap()),
        0 => {
            let (a, b) = bytes.split_at(answer.first as usize);
            let messages = [a, b].into_iter().filter(|s| !s.is_empty())
                .map(|s| String::from_utf8(s.to_vec()).unwrap()).collect();
            Ok((run?, messages))
        }
        _ => panic!("inconsistent Ended counts"),
    }
}
