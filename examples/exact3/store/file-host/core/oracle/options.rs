#[test]
fn fh_checked_options() {
    let input = std::fs::read_to_string(std::env::var_os("FH_BOUNDARY").unwrap()).unwrap();
    let mut count = 0;
    for row in input.lines().filter_map(|s| s.strip_prefix("options ")) {
        let (before, after) = row.split_once(' ').unwrap();
        let options = Options {
            replay_bytes: before.parse().unwrap(),
            ..Default::default()
        };
        assert_eq!(
            native_options(options).replay_bytes,
            after.parse::<u64>().unwrap()
        );
        count += 1;
    }
    assert!(count > 0);
}
