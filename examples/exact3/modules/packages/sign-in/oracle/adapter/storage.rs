fn update(users: &mut Vec<u32>, op: u32, user: &str) {
    loop {
        match si_revocations(op, users, user.as_bytes()).unwrap() {
            0 => return,
            u32::MAX => {
                let next = users.len().saturating_mul(2).min(u32::MAX as usize);
                assert!(next > users.len(), "revocation storage exhausted");
                users.resize(next, 0);
            }
            _ => unreachable!("String is valid UTF-8"),
        }
    }
}
