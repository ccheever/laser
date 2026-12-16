fn check_provider() -> usize {
    let mut dst = [0; 512];
    let mut seed = 0x31657272u64;
    for i in 0..1_000_000usize {
        let arg = text(&mut seed, i);
        let provider = if i % 2 == 0 {
            SignInProvider::Apple
        } else {
            SignInProvider::Google
        };
        let target = [
            Target::Ios,
            Target::Macos,
            Target::Tvos,
            Target::Android,
            Target::Web,
            Target::Linux,
            Target::Windows,
        ][i % 7];
        let (code, tag, s, expected) = match i % 5 {
            0 => (
                10,
                provider as u32,
                arg.as_str(),
                SignInError::ClientIdGrantDenied {
                    provider,
                    client_id: arg.clone(),
                },
            ),
            1 => (11, 0, "", SignInError::NonceMismatch),
            2 => (12, 0, "", SignInError::InvalidNonce),
            3 => (13, 0, arg.as_str(), SignInError::Unavailable(arg.clone())),
            _ => (
                14,
                target as u32,
                "",
                SignInError::UnsupportedOnTarget(target),
            ),
        };
        let n = k::si_error(code, tag, s.as_bytes(), true, true, &mut dst).unwrap();
        assert_eq!(&dst[..n as usize], format!("{expected:?}").as_bytes());
    }
    1_000_000
}
