macro_rules! decode_motion {
    ($event:expr, $input:expr) => {{
        use $crate::boundary::handlers;
        let event = $event;
        let action = handlers::MotionAction::new(
            event.action().into(),
            event.pointer_index(),
            event.flags().0,
        );
        let mut input = $input;
        let mut accepted = [false];
        let mut history = event.history().peekable();
        loop {
            match ash::ash_moment(false, history.peek().is_some(), accepted[0]).unwrap() {
                1 => {
                    let moment = history.next().unwrap();
                    let reply = handlers::motion(
                        handlers::MotionAction::MOVE,
                        moment.event_time() as u64,
                        moment.pointers().map(|p| (p.pointer_id(), p.x(), p.y())),
                        &mut input,
                    );
                    ash::ash_motion_reply(&mut accepted, reply, false).unwrap();
                }
                2 => {
                    let reply = handlers::motion(
                        action,
                        event.event_time() as u64,
                        event.pointers().map(|p| (p.pointer_id(), p.x(), p.y())),
                        input,
                    );
                    break ash::ash_motion_reply(&mut accepted, reply, true).unwrap() == 4;
                }
                _ => unreachable!(),
            }
        }
    }};
}
