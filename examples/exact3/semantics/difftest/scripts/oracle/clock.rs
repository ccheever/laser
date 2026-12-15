    pub fn advance(&mut self, driver: &mut Driver) -> (Vec<Event>, Vec<String>, bool) {
        let (mut steps, mut delta) = (0, 0);
        let mut events = Vec::new();
        let mut lines = Vec::new();
        loop {
            let status = crate::dt_ffi::dt_mutation_clock(
                &mut self.cursor, &mut steps, driver.live(), driver.mutation_requests(), &mut delta,
            ).unwrap();
            match status {
                0 | 2 => return (events, lines, status == 2),
                1 => {
                    let event = Event::TestClock(delta as f64);
                    lines.extend(driver.step(&event));
                    events.push(event);
                }
                _ => unreachable!(),
            }
        }
    }
}

pub(crate) fn delivered(lines: &[String]) -> bool {
    let (text, ends) = crate::script::dt_lines(lines);
    crate::dt_ffi::dt_script_delivered(&text, &ends).unwrap()
}
