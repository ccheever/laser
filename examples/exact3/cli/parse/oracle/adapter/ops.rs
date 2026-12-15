#[cfg(not(unix))]
pub(crate) fn session_unavailable(request: &Request) -> exact_op::Outcome {
    use crate::bridge::library as k;
    let v = request.verb.as_bytes();
    let len = k::xcli_session_unavailable(v, &mut []).unwrap();
    let mut message = vec![0; len.try_into().unwrap()];
    assert_eq!(len, k::xcli_session_unavailable(v, &mut message).unwrap());
    exact_op::Outcome::refused(vec![exact_diag::Diagnostic::new(
        exact_diag::ids::CLI_HOST_UNSUPPORTED,
        String::from_utf8(message).unwrap(),
    )])
}

pub(crate) fn target_at(request: &Request) -> (CommandLine, usize) {
    let line = CommandLine::new(&request.argv[1..]);
    let at = line.target_at(request.target.as_deref().unwrap_or_default());
    (line, at)
}
