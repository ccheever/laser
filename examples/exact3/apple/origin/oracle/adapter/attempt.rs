impl From<StartRefused> for Phase {
    fn from(refused: StartRefused) -> Self {
        let later = refused.retry() == Retry::Later;
        let busy = matches!(refused.why, Why::Store(Refused::Store(Refusal::Busy)));
        let retry = match ao_retry(later, busy).unwrap() {
            0 => RetryAt::Never,
            1 => RetryAt::Later,
            2 => RetryAt::Busy,
            _ => unreachable!(),
        };
        let text = refused.message();
        let need = ao_message(text.as_bytes(), &mut []).unwrap();
        let mut data = vec![0; need.try_into().unwrap()];
        assert_eq!(ao_message(text.as_bytes(), &mut data).unwrap(), need);
        Self::Refused(CString::from_vec_with_nul(data).unwrap(), retry)
    }
}

unsafe fn pump(attempt: &mut Attempt, ready: *mut *mut c_void) -> Pumped {
    *ready = ptr::null_mut();
    let mut action = ao_attempt(&mut attempt.state, 3).unwrap();
    if action == 3 {
        let Phase::Waiting(waiting) = std::mem::replace(&mut attempt.phase, Phase::Transferred)
        else {
            unreachable!()
        };
        let result = waiting.pump();
        let code = match result {
            Progress::Waiting(_) => 0,
            Progress::Ready(_) => 1,
            Progress::Refused(_) => 2,
        };
        action = ao_attempt(&mut attempt.state, code).unwrap();
        match (action, result) {
            (0, Progress::Waiting(w)) => attempt.phase = Phase::Waiting(w),
            (2, Progress::Refused(r)) => attempt.phase = r.into(),
            (1, Progress::Ready(live)) => {
                #[cfg(feature = "startup-probe")]
                attempt.probe.certify();
                *ready = Presentation::new(
                    live,
                    #[cfg(feature = "startup-probe")]
                    attempt.probe.clone(),
                    #[cfg(feature = "startup-probe")]
                    attempt.probe_wake.clone(),
                );
            }
            _ => unreachable!(),
        }
    }
    match action {
        0 => Pumped::Waiting,
        1 => Pumped::Ready,
        2 => Pumped::Refused,
        _ => panic!("an origin attempt transfers only once"),
    }
}

unsafe fn host_path(p: *const c_char) -> PathBuf {
    let bytes = CStr::from_ptr(p).to_bytes();
    let n = ao_path(bytes, &mut []).unwrap();
    let mut dst = vec![0; usize::try_from(n).unwrap()];
    assert_eq!(ao_path(bytes, &mut dst).unwrap(), n);
    PathBuf::from(String::from_utf8(dst).unwrap())
}

fn drive_wake(wake: &Wake, release: bool, measured: bool, notify: impl Fn()) {
    let mut previous = 0;
    loop {
        previous = ao_signal(measured, release, previous).unwrap();
        match previous {
            1 => notify(),
            2 => (wake.signal)(wake.context, wake.attempt),
            3 => (wake.release)(wake.context),
            0 => return,
            _ => unreachable!(),
        }
    }
}

impl Attempt {
    fn waiting(&self) -> Option<&Starting<OriginEngine>> {
        match (ao_access(self.state[0], 0).unwrap(), &self.phase) {
            (1, Phase::Waiting(slot)) => Some(slot),
            (99, _) => None,
            _ => unreachable!(),
        }
    }
    fn refusal(&self) -> Option<(&CString, RetryAt)> {
        match (ao_access(self.state[0], 1).unwrap(), &self.phase) {
            (2, Phase::Refused(text, retry)) => Some((text, *retry)),
            (99, _) => None,
            _ => unreachable!(),
        }
    }
    fn dispose(&mut self) {
        let slot = ao_access(self.state[0], 2).unwrap();
        assert_eq!(ao_attempt(&mut self.state, 4).unwrap(), 4);
        let payload = std::mem::replace(&mut self.phase, Phase::Transferred);
        match (slot, payload) {
            (1, Phase::Waiting(worker)) => drop(worker),
            (2, Phase::Refused(message, _)) => drop(message),
            (3, Phase::Transferred) => (),
            _ => unreachable!(),
        }
    }
}

fn remaining(d: Option<std::time::Duration>) -> u64 {
    let value = d.unwrap_or_default();
    ao_remaining(d.is_some(), value.as_secs(), value.subsec_nanos()).unwrap()
}
