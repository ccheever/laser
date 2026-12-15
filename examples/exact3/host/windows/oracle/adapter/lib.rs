include!("bindings.rs");
pub use display::{Frame, Held, Host};
use Input::*;

pub fn message(code: u32) -> String {
    let mut dst = [0; 96];
    let len = ffi::win_message(code, &mut dst).unwrap();
    String::from_utf8(dst[..len as usize].to_vec()).unwrap()
}

pub fn dispatch(
    host: &mut Host,
    input: Input,
    mut show: impl FnMut(Frame) -> Result<Frame, String>,
) -> Result<bool, String> {
    let (kind, a, b) = match input {
        Size(a, b) => (1, a, b),
        Down(a, b) => (2, a as u32, b as u32),
        Up(a, b) => (3, a as u32, b as u32),
        Cancel => (4, 0, 0),
        Wheel(a, b, _) => (5, a as u32, b as u32),
        Stroke(..) => (6, 0, 0),
        Expose => (7, 0, 0),
        Tick => (8, 0, 0),
        Close => (9, 0, 0),
    };
    let coord = |x: u32| ffi::win_coordinate(x as i32).unwrap();
    let mut command = 0;
    let mut flags = 0;
    let mut cursor = 0;
    let mut stage: Option<display::Painted> = None;
    let mut error = None;
    let mut leave = false;
    const _: () = assert!(exact_scene::flag::EDITABLE == 2);
    loop {
        let (w, h) = host.size();
        command = ffi::win_dispatch(
            command,
            kind,
            a,
            b,
            w,
            h,
            flags,
            host.stale(),
            host.presented().is_some(),
            error.is_some(),
            leave,
            stage.as_ref().is_some_and(|p| cursor < p.controls.len()),
        )
        .unwrap();
        let reply = match command {
            1 => host.resize((a, b)),
            2 => host.pointer_down(coord(a), coord(b)),
            3 => host.pointer_up(coord(a), coord(b)),
            4 => Ok(host.pointer_leave()),
            5 => {
                let Wheel(_, _, dy) = input else {
                    unreachable!()
                };
                host.wheel(coord(a), coord(b), dy)
            }
            6 => {
                let Stroke(key, held, repeat) = input else {
                    unreachable!()
                };
                host.stroke(key, held, repeat)
                    .map(|r| leave = r != display::After::Stay)
            }
            10 => return Ok(true),
            11 => return Ok(false),
            12 => show(host.presented().unwrap().frame.clone()).map(drop),
            13 => {
                let p = host.stage();
                cursor = 0;
                stage = Some(p);
                Ok(())
            }
            14 => {
                flags = host
                    .snapshot()
                    .item(stage.as_ref().unwrap().controls[cursor].node)
                    .map_or(0, |i| i.node.flags);
                cursor += 1;
                Ok(())
            }
            15 => {
                let mut p = stage.take().unwrap();
                match show(p.frame) {
                    Ok(f) => {
                        p.frame = f;
                        stage = Some(p);
                        Ok(())
                    }
                    Err(e) => Err(e),
                }
            }
            16 => host.present(stage.take().unwrap()),
            17 => return Err(message(command)),
            18 => return Err(error.unwrap()),
            _ => unreachable!(),
        };
        error = reply.err();
    }
}
