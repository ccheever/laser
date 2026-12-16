fn views_camera(c: &crate::Camera) -> [u32; 15] {
    use crate::Lens;
    let (t, q, s) = (c.pose.translation, c.pose.rotation, c.pose.scale);
    let (tag, size, near, shift) = match c.lens {
        Lens::Orthographic { height, shift } => (0, height, 0., shift),
        Lens::Perspective { fov_y, near, shift } => (1, fov_y, near, shift),
    };
    [
        t.x.to_bits(),
        t.y.to_bits(),
        t.z.to_bits(),
        q.x.to_bits(),
        q.y.to_bits(),
        q.z.to_bits(),
        q.w.to_bits(),
        s.x.to_bits(),
        s.y.to_bits(),
        s.z.to_bits(),
        tag,
        size.to_bits(),
        near.to_bits(),
        shift.x.to_bits(),
        shift.y.to_bits(),
    ]
}

fn views_frame(words: &[u32]) -> crate::Camera {
    use crate::{Camera, Lens};
    let f = |i: usize| f32::from_bits(words[i]);
    let pose = Pose {
        translation: Vec3 {
            x: f(0),
            y: f(1),
            z: f(2),
        },
        rotation: Quat {
            x: f(3),
            y: f(4),
            z: f(5),
            w: f(6),
        },
        scale: Vec3 {
            x: f(7),
            y: f(8),
            z: f(9),
        },
    };
    let shift = Vec2 { x: f(13), y: f(14) };
    let lens = match words[10] {
        0 => Lens::Orthographic {
            height: f(11),
            shift,
        },
        1 => Lens::Perspective {
            fov_y: f(11),
            near: f(12),
            shift,
        },
        _ => panic!("invalid lens"),
    };
    Camera { pose, lens }
}

struct ViewsTicket<'a>(&'a mut crate::reading::host::Session, bool);
impl Drop for ViewsTicket<'_> {
    fn drop(&mut self) {
        let reading = &mut *self.0;
        let code = reading.finish(0, self.1);
        if !std::thread::panicking() {
            assert_eq!(code.unwrap(), 1);
        }
    }
}

impl Looks {
    pub(crate) fn views_read(
        &mut self,
        reading: &mut crate::reading::host::Session,
        view: u32,
        tick: u64,
        camera: &mut Option<crate::Camera>,
        before: &mut Option<crate::Camera>,
        codec: Option<&ViewsScalar>,
        births: Vec<u64>,
    ) {
        use crate::views_word::Token;
        let mut frames = Vec::new();
        if let Some(c) = camera {
            frames.extend(views_camera(c));
            if let Some(b) = before {
                frames.extend(views_camera(b));
            }
        }
        let whole = match reading
            .start(0, view, self.serial, self.emptied, tick, &frames)
            .unwrap()
        {
            1 => false,
            2 => true,
            _ => panic!("renderer read refused"),
        };
        let mut ticket = ViewsTicket(reading, false);
        let reading = &mut *ticket.0;
        let mut transfer = |key: &RowKey, kind, born, changed, value, prior, previous| {
            let (instance, a, b, data): (_, _, _, &[u8]) = match &key.0 {
                Owner::Entity(e) => (false, e.index, e.generation, &[]),
                Owner::Instance { scope, key } => (true, scope.0, scope.1, key),
            };
            assert_eq!(
                reading
                    .transfer(
                        0, kind, instance, a, b, data, key.1, born, changed, value, prior, previous
                    )
                    .unwrap(),
                1
            );
        };
        let unpack = |v: &Erased| {
            let any = v.as_any();
            codec
                .and_then(|c| (c.unpack)(any))
                .or_else(|| any.downcast_ref::<Token>().map(|t| t.0))
        };
        let mut slots = Vec::new();
        for (key, slot) in self.rows.views_keys() {
            let row = self.rows.at(slot);
            let visible = row.before.as_ref().filter(|_| row.changed == self.serial);
            // Open values stay borrowed from their original typed slots.
            let word = unpack(&row.value);
            let value = word.map(u64::from).unwrap_or(slot as u64);
            let prior = visible
                .and_then(unpack)
                .map(u64::from)
                .unwrap_or(slot as u64);
            transfer(
                key,
                0,
                row.born,
                row.changed,
                value,
                prior,
                visible.is_some(),
            );
            slots.push((
                key.1,
                slot,
                word.is_some(),
                row.value.as_any().is::<Token>(),
            ));
        }
        let serial = self.serial;
        if !whole {
            let mut removed = births.into_iter();
            for event in self.log.iter().filter(|e| e.serial == serial) {
                // Rust's removal sentinel has no slot. The K reader requires
                // the original nonzero birth even on a removal.
                let born = if event.change == Change::Removed {
                    removed.next().unwrap()
                } else {
                    event.at.born
                };
                transfer(&event.key, event.change as u32 + 1, born, 0, 0, 0, false);
            }
        }
        let mut counts = [0; 2];
        frames.fill(0);
        assert_eq!(reading.publish(0, &mut frames, &mut counts).unwrap(), 1);
        assert_eq!(counts[0] as usize, slots.len());
        if !frames.is_empty() {
            *camera = Some(views_frame(&frames));
        }
        if frames.len() == 30 {
            *before = Some(views_frame(&frames[15..]));
        }
        for (i, &(look, slot, scalar, token)) in slots.iter().enumerate() {
            let mut words = [0; 3];
            assert_eq!(reading.lookup(0, i as u32, look, &mut words).unwrap(), 1);
            let row = self.rows.at_mut(slot);
            if scalar {
                let pack = |v: u64| {
                    if token {
                        boxed(Token(v as u32))
                    } else {
                        (codec.unwrap().pack)(v as u32)
                    }
                };
                row.value = pack(words[0]);
                if words[2] != 0 {
                    row.before = Some(pack(words[1]));
                }
            } else {
                assert_eq!(words[0], slot as u64);
            }
        }
        let mut log = self.log.iter_mut().filter(|e| e.serial == serial);
        for i in 0..counts[1] {
            let mut result = [0; 2];
            assert_eq!(reading.notice(0, i, &mut result).unwrap(), 1);
            if whole {
                assert_eq!(result, [slots[i as usize].0, 1]);
            } else {
                let event = log.next().unwrap();
                assert_eq!(result[0], event.key.1);
                event.change = match result[1] {
                    1 => Change::Added,
                    2 => Change::Changed,
                    3 => Change::Removed,
                    _ => panic!("invalid overlay event"),
                };
            }
        }
        assert!(whole || log.next().is_none());
        ticket.1 = true;
    }
}
