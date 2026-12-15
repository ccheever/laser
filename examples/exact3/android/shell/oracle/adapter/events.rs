macro_rules! decode_key {
    ($event:expr, $claims_key:expr, $input:expr) => {{
        use $crate::{Input, KeySample, Phase};
        let event = $event;
        let code: i32 = event.key_code().into();
        let repeat_count = event.repeat_count();
        let request = ash::ash_event_key(
            ash::ash_controller(event.source().into()).unwrap(),
            false,
            event.action().into(),
            code,
            repeat_count,
            event.flags().cancelled(),
        )
        .unwrap();
        let phase = match request {
            1 if $claims_key(code) => Some(Phase::Down),
            2 => Some(Phase::Down),
            3 => Some(Phase::Up),
            4 => Some(Phase::Cancel),
            _ => None,
        };
        phase.is_some_and(|phase| {
            $input(Input::Key(KeySample {
                device: event.device_id(),
                code,
                scan_code: event.scan_code(),
                phase,
                at_ns: event.event_time() as u64,
                repeat_count,
            }))
        })
    }};
}
pub(crate) const JOYSTICK_SOURCE_BITS: i32 = 0x0100_0000;
pub(crate) fn android_gamepad_button(code: i32) -> Option<u8> {
    let v = ash::ash_button(code).unwrap();
    (v != 255).then_some(v as u8)
}
macro_rules! decode_world_key {
    ($event:expr, $connected:expr, $claims_key:expr, $input:expr) => {{
        let event = $event;
        if !ash::ash_controller(event.source().into()).unwrap() {
            decode_key!(event, $claims_key, $input)
        } else {
            let code: i32 = event.key_code().into();
            let request = ash::ash_event_key(
                true,
                $connected,
                event.action().into(),
                code,
                event.repeat_count(),
                false,
            )
            .unwrap();
            match request {
                5 => true,
                6 | 7 => $input($crate::Input::PadButton($crate::PadButtonSample {
                    device: event.device_id(),
                    button: $crate::events::android_gamepad_button(code).unwrap(),
                    down: request == 6,
                    at_ns: event.event_time() as u64,
                })),
                _ => false,
            }
        }
    }};
}
pub(crate) fn decode_pad_axes(
    source: i32,
    connected: bool,
    device: i32,
    at_ns: u64,
    mut axis_value: impl FnMut(i32) -> f32,
    mut input: impl FnMut(crate::Input) -> bool,
) -> bool {
    if !ash::ash_joystick(source, connected).unwrap() {
        return false;
    }
    let mut accepted = false;
    for axis in 0..6 {
        let mut request = ash::ash_axis(axis).unwrap();
        let mut retry = false;
        loop {
            let value = axis_value(request);
            match ash::ash_axis_reply(axis, value.to_bits(), retry).unwrap() {
                -1 => break,
                0 => {
                    accepted |= input(crate::Input::PadAxis(crate::PadAxisSample {
                        device,
                        axis: axis as u8,
                        value,
                        at_ns,
                    }));
                    break;
                }
                next => {
                    request = next;
                    retry = true;
                }
            }
        }
    }
    accepted
}
