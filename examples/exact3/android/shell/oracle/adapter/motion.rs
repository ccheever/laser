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
        let mut accepted = false;
        let mut history = event.history().peekable();
        loop {
            match ash::ash_moment(false, history.peek().is_some(), accepted).unwrap() {
                1 => {
                    let moment = history.next().unwrap();
                    accepted |= handlers::motion(
                        handlers::MotionAction::MOVE,
                        moment.event_time() as u64,
                        moment.pointers().map(|p| (p.pointer_id(), p.x(), p.y())),
                        &mut input,
                    );
                }
                2 => {
                    accepted |= handlers::motion(
                        action,
                        event.event_time() as u64,
                        event.pointers().map(|p| (p.pointer_id(), p.x(), p.y())),
                        input,
                    );
                    break ash::ash_moment(true, false, accepted).unwrap() == 4;
                }
                _ => unreachable!(),
            }
        }
    }};
}
