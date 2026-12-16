// Windows owns native pointers, the system calling convention, platform
// errors and scheduling. A fresh request buffer lives on each callback stack.
use crate::ffi;
use exact_plan::Plan;
use exact_windows::{dispatch, Frame, Held, Host, Input};
use std::{
    mem::size_of,
    ptr::{null, null_mut},
    sync::mpsc::{self, Receiver, RecvTimeoutError, Sender},
    thread,
    time::{Duration, Instant},
};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{LibraryLoader::GetModuleHandleW, Ole::*},
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
};

fn fault(code: u32, hr: u32, detail: &str) -> String {
    let mut dst = vec![0; detail.len() + 64];
    let n = ffi::win_fault(code, hr, detail.as_bytes(), &mut dst).unwrap();
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}

pub fn run(plan: Plan) -> Result<(), String> {
    let mut plan = Some(plan);
    let mut class = WNDCLASSW::default();
    let mut hwnd = null_mut();
    let mut rect = RECT::default();
    let mut msg = MSG::default();
    let mut channel = None;
    let mut sender = None;
    let mut worker = None;
    let mut detail = String::new();
    let mut state = [0; 8];
    let (mut cmd, mut reply) = (0, 0);
    unsafe {
        loop {
            cmd = ffi::win_window(cmd, reply, msg.wParam != 0, &mut state).unwrap();
            reply = 1;
            match cmd {
                1 => reply = OleInitialize(null()),
                2 => {
                    reply =
                        (!SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)
                            .is_null()) as i32
                }
                3 => {
                    class = WNDCLASSW {
                        hInstance: GetModuleHandleW(null()),
                        hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                        lpszClassName: w!("ExactWindow"),
                        lpfnWndProc: Some(procedure),
                        ..Default::default()
                    };
                    reply = RegisterClassW(&class) as i32;
                }
                4 => {
                    let (tx, rx) = mpsc::channel::<Input>();
                    // Keep the address valid while DestroyWindow can reenter.
                    sender = Some(Box::new(tx));
                    channel = Some(rx);
                    hwnd = CreateWindowExW(
                        0,
                        class.lpszClassName,
                        w!("Exact"),
                        state[6],
                        CW_USEDEFAULT,
                        CW_USEDEFAULT,
                        state[2] as i32,
                        state[3] as i32,
                        null_mut(),
                        null_mut(),
                        class.hInstance,
                        null(),
                    );
                    reply = (!hwnd.is_null()) as i32;
                }
                5 => {
                    SetLastError(0);
                    SetWindowLongPtrW(
                        hwnd,
                        GWLP_USERDATA,
                        sender.as_deref().unwrap() as *const Sender<Input> as isize,
                    );
                    reply = (GetLastError() == 0) as i32;
                }
                6 => reply = GetClientRect(hwnd, &mut rect),
                7 => {
                    ShowWindow(hwnd, state[7] as i32);
                }
                8 => {
                    let handle = hwnd as usize;
                    let p = plan.take().unwrap();
                    let rx = channel.take().unwrap();
                    let size = (rect.right as u32, rect.bottom as u32);
                    let stopped = state[5];
                    match thread::Builder::new()
                        .stack_size(state[4] as usize)
                        .spawn(move || {
                            let outcome =
                                std::panic::catch_unwind(move || engine(handle, p, size, rx));
                            PostMessageW(handle as HWND, stopped, 0, 0);
                            let code = ffi::win_unwind(true, outcome.is_err()).unwrap();
                            if code == 0 {
                                outcome.unwrap()
                            } else {
                                Err(fault(code, 0, ""))
                            }
                        }) {
                        Ok(join) => worker = Some(join),
                        Err(e) => {
                            detail = e.to_string();
                            reply = 0;
                        }
                    }
                }
                9 => reply = GetMessageW(&mut msg, null_mut(), 0, 0),
                10 => {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                11 => {
                    let _ = sender.as_ref().unwrap().send(Input::Close);
                }
                12 => {
                    reply = match worker.take().unwrap().join() {
                        Ok(Ok(())) => 0,
                        Err(_) => 1,
                        Ok(Err(e)) => {
                            detail = e;
                            2
                        }
                    }
                }
                13 => {
                    DestroyWindow(hwnd);
                }
                14 => {
                    UnregisterClassW(class.lpszClassName, class.hInstance);
                }
                15 => OleUninitialize(),
                16 => detail = std::io::Error::last_os_error().to_string(),
                0 => {
                    return match state[0] {
                        0 => Ok(()),
                        12 => Err(detail),
                        code => Err(fault(code, state[1], &detail)),
                    }
                }
                _ => unreachable!(),
            }
        }
    }
}

unsafe extern "system" fn procedure(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    std::panic::catch_unwind(|| handle(hwnd, msg, wp, lp)).unwrap_or_else(|_| {
        PostQuitMessage(ffi::win_unwind(false, true).unwrap() as i32);
        0
    })
}

// The static bytes come directly from the K literal. K returns the range.
fn stroke(start: u32, end: u32, flags: u32, repeat: u32) -> Input {
    let key = &include_str!("keys.txt")[start as usize..end as usize];
    Input::Stroke(
        key,
        Held {
            shift: flags & 1 != 0,
            control: flags & 2 != 0,
            alt: flags & 4 != 0,
            meta: flags & 8 != 0,
        },
        repeat != 0,
    )
}

unsafe fn handle(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let mut data = [0; 10];
    let mut paint = PAINTSTRUCT::default();
    let mut tx = None;
    let (mut cmd, mut reply, mut answer) = (0, 0, 0);
    loop {
        cmd = ffi::win_event(cmd, msg, wp as u64, lp as u32, reply, &mut data).unwrap();
        reply = 0;
        match cmd {
            0 => return 0,
            1 => {
                let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const Sender<Input>;
                tx = ptr.as_ref().cloned();
                reply = tx.is_some() as i32;
            }
            2 => answer = DefWindowProcW(hwnd, msg, wp, lp),
            3 => PostQuitMessage(0),
            4 => {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            }
            5 => {
                BeginPaint(hwnd, &mut paint);
            }
            6 => {
                EndPaint(hwnd, &paint);
            }
            7 => {
                SetWindowPos(
                    hwnd,
                    null_mut(),
                    data[5] as i32,
                    data[6] as i32,
                    data[7] as i32,
                    data[8] as i32,
                    data[9],
                );
            }
            8 => {
                SetCapture(hwnd);
            }
            9 => reply = (GetCapture() == hwnd) as i32,
            10 => {
                ReleaseCapture();
            }
            11 => {
                let mut p = POINT {
                    x: data[0] as i32,
                    y: data[1] as i32,
                };
                reply = ScreenToClient(hwnd, &mut p);
                data[0] = p.x as u32;
                data[1] = p.y as u32;
            }
            12..=16 => {
                let vk = match cmd {
                    12 => VK_SHIFT,
                    13 => VK_CONTROL,
                    14 => VK_MENU,
                    15 => VK_LWIN,
                    _ => VK_RWIN,
                };
                reply = GetKeyState(vk as i32) as i32;
            }
            17 => return 1,
            18 => return answer,
            21..=28 => {
                let (x, y) = (data[0] as i32, data[1] as i32);
                let event = match cmd {
                    21 => Input::Close,
                    22 => Input::Size(data[0], data[1]),
                    23 => Input::Down(x, y),
                    24 => Input::Up(x, y),
                    25 => Input::Cancel,
                    26 => Input::Expose,
                    27 => Input::Wheel(x, y, f32::from_bits(data[2])),
                    28 => stroke(data[0], data[1], data[3], data[4]),
                    _ => unreachable!(),
                };
                let _ = tx.as_ref().unwrap().send(event);
            }
            31 => PostQuitMessage(data[9] as i32),
            30 => {
                // The build supplies the same overflow-checks setting as rustc.
                reply = include!("overflow.rs") as i32;
                let r = *(lp as *const RECT);
                data[5..9].copy_from_slice(&[
                    r.left as u32,
                    r.top as u32,
                    r.right as u32,
                    r.bottom as u32,
                ]);
            }
            _ => unreachable!(),
        }
    }
}

fn wait_seconds(at: f64, now: f64) -> f64 {
    ffi::win_wait(at, now).unwrap()
}

fn milliseconds(seconds: f64) -> f64 {
    ffi::win_time(seconds).unwrap()
}

fn engine(handle: usize, plan: Plan, size: (u32, u32), rx: Receiver<Input>) -> Result<(), String> {
    let mut op = ffi::win_engine(0, 0).unwrap();
    assert_eq!(op, 1);
    let boot = Host::boot(plan, "/", (), (), size);
    op = ffi::win_engine(op, if boot.is_ok() { 0 } else { 3 }).unwrap();
    let mut host = match op {
        2 => boot.unwrap(),
        11 => return Err(boot.err().unwrap()),
        _ => unreachable!(),
    };
    let start = Instant::now();
    let now = move || milliseconds(start.elapsed().as_secs_f64());
    let clock = host.lend_clock(Box::new(now));
    op = ffi::win_engine(op, if clock.is_ok() { 0 } else { 3 }).unwrap();
    match op {
        3 => clock.unwrap(),
        11 => return Err(clock.unwrap_err()),
        _ => unreachable!(),
    }
    let (frames, incoming) = mpsc::sync_channel::<Frame>(0);
    let (results, done) = mpsc::sync_channel(0);
    thread::scope(|scope| {
        scope.spawn(move || {
            let mut action = ffi::win_frame(7, true).unwrap();
            let mut frame = None;
            let mut result = None;
            loop {
                let ok = match action {
                    5 => {
                        frame = incoming.recv().ok();
                        frame.is_some()
                    }
                    6 => {
                        let f = frame.take().unwrap();
                        result = Some(present(handle as HWND, &f).map(|_| f));
                        true
                    }
                    7 => results.send(result.take().unwrap()).is_ok(),
                    0 => break,
                    _ => unreachable!(),
                };
                action = ffi::win_frame(action, ok).unwrap();
            }
        });
        let show = move |frame: Frame| {
            let mut frame = Some(frame);
            let mut result = None;
            let mut request = ffi::win_frame(0, true).unwrap();
            loop {
                let ok = match request {
                    1 => frames.send(frame.take().unwrap()).is_ok(),
                    2 => {
                        result = done.recv().ok();
                        result.is_some()
                    }
                    3 => return Err(fault(16, 0, "")),
                    4 => return result.take().unwrap(),
                    _ => unreachable!(),
                };
                request = ffi::win_frame(request, ok).unwrap();
            }
        };
        let mut next = None;
        let mut deadline = None;
        let mut error = None;
        let mut reply = 0;
        loop {
            op = ffi::win_engine(op, reply).unwrap();
            reply = match op {
                0 => return Ok(()),
                4 | 6 => {
                    let input = if op == 4 {
                        Input::Tick
                    } else {
                        next.take().unwrap()
                    };
                    match dispatch(&mut host, input, &show) {
                        Ok(keep) => keep as u32,
                        Err(e) => {
                            error = Some(e);
                            3
                        }
                    }
                }
                5 => {
                    deadline = host.deadline();
                    deadline.is_some() as u32
                }
                7 | 8 => {
                    let event = if op == 7 {
                        let secs = wait_seconds(deadline.unwrap(), now());
                        rx.recv_timeout(Duration::from_secs_f64(secs))
                    } else {
                        rx.recv().map_err(|_| RecvTimeoutError::Disconnected)
                    };
                    match event {
                        Ok(input) => {
                            next = Some(input);
                            0
                        }
                        Err(RecvTimeoutError::Timeout) => 1,
                        Err(RecvTimeoutError::Disconnected) => 2,
                    }
                }
                9 | 10 => match host.wake(now()) {
                    Ok(()) => 0,
                    Err(e) => {
                        error = Some(e);
                        3
                    }
                },
                11 => return Err(error.unwrap()),
                _ => unreachable!(),
            }
        }
    })
}

fn present(hwnd: HWND, frame: &Frame) -> Result<(), String> {
    let mut dc = null_mut();
    let mut dib = [0; 5];
    let (mut cmd, mut ok) = (0, true);
    unsafe {
        loop {
            cmd = ffi::win_paint(cmd, frame.width, frame.height, ok, &mut dib).unwrap();
            ok = match cmd {
                1 => {
                    dc = GetDC(hwnd);
                    !dc.is_null()
                }
                2 => {
                    let info = BITMAPINFO {
                        bmiHeader: BITMAPINFOHEADER {
                            biSize: size_of::<BITMAPINFOHEADER>() as u32,
                            biWidth: dib[0] as i32,
                            biHeight: dib[1] as i32,
                            biPlanes: dib[2] as u16,
                            biBitCount: dib[3] as u16,
                            biCompression: dib[4],
                            ..Default::default()
                        },
                        ..Default::default()
                    };
                    SetDIBitsToDevice(
                        dc,
                        0,
                        0,
                        frame.width,
                        frame.height,
                        0,
                        0,
                        0,
                        frame.height,
                        frame.pixels.as_ptr().cast(),
                        &info,
                        DIB_RGB_COLORS,
                    ) != 0
                }
                3 | 4 => {
                    ReleaseDC(hwnd, dc);
                    true
                }
                7 => IsIconic(hwnd) != 0,
                5 => return Err(fault(13, 0, &std::io::Error::last_os_error().to_string())),
                6 => return Err(fault(14, 0, "")),
                0 => return Ok(()),
                _ => unreachable!(),
            }
        }
    }
}
