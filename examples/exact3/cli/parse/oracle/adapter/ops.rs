#[cfg(not(unix))]
pub(crate) fn session_unavailable(request: &Request) -> exact_op::Outcome {
    use crate::bridge::library as k;
    let v = request.verb.as_bytes();
    let len = k::xcli_session_unavailable(v, &mut []).unwrap();
    let mut message = vec![0; len as usize];
    assert_eq!(len, k::xcli_session_unavailable(v, &mut message).unwrap());
    let word = |i| u32::from_le_bytes(message[i..i + 4].try_into().unwrap());
    assert_eq!((word(0), word(4), word(12)), (1, 1, len - 16));
    let id = match word(8) {
        3 => exact_diag::ids::CLI_HOST_UNSUPPORTED,
        _ => unreachable!(),
    };
    exact_op::Outcome::refused(vec![exact_diag::Diagnostic::new(
        id,
        String::from_utf8(message.split_off(16)).unwrap(),
    )])
}

pub(crate) fn target_at(request: &Request) -> (CommandLine, usize) {
    let line = CommandLine::new(&request.argv[1..]);
    let at = line.target_at(request.target.as_deref().unwrap_or_default());
    (line, at)
}
