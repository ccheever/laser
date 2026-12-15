// The normal tests seed identity draws. Force the kernel source here.
#[test]
fn fh_live_draw() {
    let mut names = Names::default();
    names.draws.store(0, std::sync::atomic::Ordering::Relaxed);
    let x = names.draw().unwrap();
    assert_ne!(x as u64, 0);
    assert_ne!(x >> 64, 0);
}

#[test]
fn fh_live_put() {
    use std::os::unix::fs::FileExt;
    let temp = tempfile::tempdir().unwrap();
    let actual = temp.path().join("actual");
    let expected = temp.path().join("expected");
    let reference = File::create(&expected).unwrap();
    let file = File::create(&actual).unwrap();
    let mut names = Names::default();
    for at in [31, 0, 512, 35] {
        let bytes = [at as u8, 1, 0, 255, 65, 83];
        reference.write_all_at(&bytes, at).unwrap();
        names.put(&file, at, &bytes).unwrap();
        assert_eq!(fs::read(&actual).unwrap(), fs::read(&expected).unwrap());
    }
}
