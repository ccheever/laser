#[track_caller]
fn resource_refused(status: u32, write: bool, name: &str) -> ! {
    let mut buffer = [0; 128];
    let reason = crate::gc::gc_resource_reason(status, write, &mut buffer).unwrap();
    assert_ne!(reason.written, 0);
    let text = std::str::from_utf8(&buffer[..reason.written as usize]).unwrap();
    let (prefix, suffix) = text.split_at(reason.split as usize);
    panic!("{prefix}{name}{suffix}")
}
