fn mode(&self) -> u32 {
    let same = *lock(&self.trying) == Some(thread::current().id());
    crate::k::ao_scope(same, false).unwrap()
}

fn acquire(&self, blocking: bool) -> Result<impl CredentialLease + '_, SecretError> {
    let mode = self.mode();
    let (primed, refused) = {
        let answers = lock(&self.primed);
        (
            answers.is_some(),
            answers.as_ref().and_then(|a| a.refused.clone()),
        )
    };
    let action = crate::k::ao_lease(mode, primed, refused.is_some(), blocking).unwrap();
    let inner = match action {
        0 => Some(self.inner.try_lease()?),
        1 | 2 => {
            let now = Instant::now();
            let deadline = if action == 1 { now + LEASE_WAIT } else { now };
            Some(wait_for_lease(deadline, || match self.inner.try_lease() {
                Ok(lease) => Ok(Some(lease)),
                Err(SecretError::Busy) => Ok(None),
                Err(error) => Err(error),
            })?)
        }
        3 => None,
        4 => return Err(refused.unwrap()),
        _ => unreachable!(),
    };
    Ok(Held {
        inner,
        answers: &self.primed,
        mode,
    })
}
