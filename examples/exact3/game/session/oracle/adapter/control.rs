use crate::ffi;
impl Held {
    fn identity(&self) -> (u32, u32, u32) {
        match self {
            Self::Bindings(_) => (1, 0, 0),
            Self::Pad(i, _) => (2, *i, 0),
            Self::PadButton(i, _) => (3, *i, 0),
            Self::PadAxis(i, a, _) => (4, *i, *a as u32),
            Self::Contact(_) => (5, 0, 0),
            Self::Key(_) => (6, 0, 0),
            Self::Button(_) => (7, 0, 0),
            Self::Action(_) => (8, 0, 0),
        }
    }
    fn request(&self, as_read: bool) -> ffi::GsControl {
        let (t, i, _) = self.identity();
        ffi::gs_control(t, i, as_read).unwrap()
    }
    pub(super) fn read(id: ConnectionId, raw: &RawEvent) -> Option<(Self, bool)> {
        let (t, pressed, bits) = match raw {
            RawEvent::Key { down, .. } => (1, *down, 0),
            RawEvent::PointerButton { down, .. } => (2, *down, 0),
            RawEvent::GamepadButton { down, .. } => (3, *down, 0),
            RawEvent::GamepadAxis { value, .. } => (4, false, value.to_bits()),
            RawEvent::Motion(_) => (5, false, 0),
            RawEvent::Wheel(_) => (6, false, 0),
            RawEvent::WheelTravel(_) => (7, false, 0),
            RawEvent::Pointer(_) => (8, false, 0),
        };
        let r = ffi::gs_read_control(t, id.0, pressed, bits).unwrap();
        let held = match (r.tag, raw) {
            (0, _) => return None,
            (6, RawEvent::Key { code, .. }) => Self::Key(code.clone()),
            (7, RawEvent::PointerButton { button, .. }) => Self::Button(*button),
            (3, RawEvent::GamepadButton { button, .. }) => Self::PadButton(r.index, *button),
            (4, RawEvent::GamepadAxis { axis, value }) => Self::PadAxis(r.index, *axis, *value),
            _ => unreachable!(),
        };
        Some((held, r.down != 0))
    }
    pub(super) fn same(&self, other: &Self) -> bool {
        let (a, i, x) = self.identity();
        let (b, j, y) = other.identity();
        ffi::gs_same_control(a, b, i, j, x, y, self == other).unwrap()
    }
    pub(super) fn action(&self) -> Option<&String> {
        match (self.request(false).action, self) {
            (0, _) => None,
            (1, Self::Action(s)) => Some(s),
            _ => unreachable!(),
        }
    }
    pub(super) fn pad(&self) -> Option<u32> {
        match self.request(false).pad {
            0 => None,
            1 => Some(self.identity().1),
            _ => unreachable!(),
        }
    }
    pub(super) fn told(&self, as_read: bool) -> Option<(ConnectionId, RawEvent)> {
        let r = self.request(as_read);
        let raw = match (r.event, self) {
            (0, _) => return None,
            (1, Self::Key(code)) => RawEvent::Key {
                code: code.clone(),
                down: true,
            },
            (2, Self::Button(button)) => RawEvent::PointerButton {
                button: *button,
                down: true,
            },
            (3, Self::PadButton(_, button)) => RawEvent::GamepadButton {
                button: *button,
                down: true,
            },
            (4, Self::PadAxis(_, axis, value)) => RawEvent::GamepadAxis {
                axis: *axis,
                value: *value,
            },
            (5, Self::Contact(pointer)) => RawEvent::Pointer(pointer.clone()),
            (6, Self::Contact(pointer)) => RawEvent::Pointer(Pointer {
                phase: Phase::Down,
                ..pointer.clone()
            }),
            _ => unreachable!(),
        };
        Some((ConnectionId(r.connection), raw))
    }
    pub(super) fn kept(&self, hub: &Hub) -> bool {
        let r = self.request(false);
        let id = ConnectionId(r.connection);
        let (down, axis) = match (r.query, self) {
            (0, _) => (false, 0),
            (1, Self::Key(code)) => (hub.down(id, &Control::Key(code.clone())), 0),
            (2, Self::Button(b)) => (hub.down(id, &Control::PointerButton(*b)), 0),
            (3, Self::PadButton(_, b)) => (hub.down(id, &Control::GamepadButton(*b)), 0),
            (4, Self::PadAxis(_, a, _)) => (false, hub.axis(id, *a).to_bits()),
            (5, Self::Contact(c)) => (hub.has_contact(id, c.view), 0),
            _ => unreachable!(),
        };
        ffi::gs_query_result(r.query, axis, down).unwrap()
    }
}
