let mut state = self.bodies.borrow_mut();
        let args = [0, action.is_some() as u32, action.map_or(0, |id| id.0)];
        let reply = crate::shapes_bridge::observed_emit(73, &args, &[&state, &body]);
        match reply.as_bytes()[0] {
            b'H' => reply[1..].into(),
            b'I' => {
                let (name, next) = reply[1..].split_once('\n').unwrap();
                *state = next.to_owned();
                name.into()
            }
            _ => unreachable!(),
        }
