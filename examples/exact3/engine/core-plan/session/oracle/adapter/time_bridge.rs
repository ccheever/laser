impl<const DATA: bool, const SELECT: u32> Session<DATA, SELECT> {
    fn time_turn(&mut self, next: Option<crate::live_time::TimeContext>)
        -> Result<bool, super::ActionError> {
        let state = self.state.as_mut();
        let live = state.as_ref().and_then(|s| s.live_times.as_deref());
        let mut msg = super::port::time_open(live.map(|lt| &lt.context), next.as_ref(), self.now_ms);
        let context = match msg[0] {
            0 => return Ok(false),
            1 => next.as_ref().unwrap(),
            2 => &live.unwrap().context,
            code => panic!("time request {code}"),
        };
        let mut names = self.mounted.names.clone();
        let result = self.core.turn(|turn| {
            live.unwrap().stage(turn, &mut names, f64::from_bits(msg[1]), context)
        });
        let changed = result.as_ref().is_ok_and(|(_, changed)| *changed);
        match super::port::native::ffi::cp_session_time_reply(result.is_ok(), changed, &mut msg).unwrap() {
            0 => {
                let (times, _) = result.unwrap();
                self.mounted.names = names;
                state.unwrap().live_times = Some(Box::new(times));
                Ok(msg[1] != 0)
            }
            7 => Err(super::ActionError::Core(result.err().unwrap())),
            code => panic!("time reply {code}"),
        }
    }
}
