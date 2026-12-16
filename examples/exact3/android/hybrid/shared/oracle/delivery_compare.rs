// Compile the original JNI entry points as modules. The VM, session,
// clipboard and engine below supply controlled replies and record calls.
use std::cell::RefCell;
use std::ptr;

mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}

#[path = "clipboard.rs"]
mod clipboard_entry;
#[path = "dynamic_colours.rs"]
mod palette_entry;

type JLong = i64;
type JBoolean = u8;
type JSize = i32;
type JClass = *mut u8;
type JString = *mut u8;
type JArray = *mut u8;
type JIntArray = *mut u8;
type JLongArray = *mut u8;
type JNIEnv = *mut Vm;
const FN_GET_ARRAY_LENGTH: usize = 171;
const FN_SET_LONG_ARRAY_REGION: usize = 212;

thread_local! {
    static TRACE: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
}
fn event(op: u32) {
    TRACE.with(|trace| trace.borrow_mut().push(op));
}
fn check(expected: &[u32]) {
    TRACE.with(|trace| {
        let mut v = trace.borrow_mut();
        assert_eq!(*v, expected);
        v.clear();
    });
}

struct Vm {
    length: i32,
    stamp: Option<i64>,
    allocate: bool,
    readable: bool,
}
extern "C" fn length(env: JNIEnv, _: JArray) -> JSize {
    event(1);
    unsafe { (*env).length }
}
extern "C" fn write(env: JNIEnv, _: JLongArray, _: JSize, _: JSize, value: *const JLong) {
    event(6);
    unsafe { (*env).stamp = Some(*value) }
}
fn env_fn(_: JNIEnv, id: usize) -> *const () {
    match id {
        FN_GET_ARRAY_LENGTH => length as *const (),
        FN_SET_LONG_ARRAY_REGION => write as *const (),
        _ => unreachable!(),
    }
}
unsafe fn new_jstring(env: JNIEnv, text: &str) -> JString {
    assert_eq!(text, "text");
    event(8);
    if (*env).allocate {
        ptr::dangling_mut()
    } else {
        ptr::null_mut()
    }
}

mod clipboard {
    pub struct Mount {
        pub session: u64,
        pub generation: u32,
        pub lifecycle: i64,
        pub account: i64,
    }
}
#[derive(Clone, Copy)]
struct Header {
    session: u64,
    generation: u32,
}
struct Snapshot {
    header: Header,
}
struct Engine(usize);
impl Engine {
    fn take_clipboard_writes(&mut self, mut push: impl FnMut(&str)) {
        for _ in 0..self.0 {
            event(3);
            push("pending");
        }
        event(3);
    }
}
struct Writes {
    ticket: u64,
    issue: bool,
    finish: Option<(u64, bool)>,
}
impl Writes {
    fn observe(&mut self, m: clipboard::Mount) {
        event(2);
        assert_eq!(
            (m.session, m.generation, m.lifecycle, m.account),
            (8, 7, -2, -1)
        );
    }
    fn push(&mut self, text: &str) {
        assert_eq!(text, "pending");
        event(4);
    }
    fn next(&mut self) -> Option<(u64, String)> {
        event(5);
        self.issue.then(|| (self.ticket, String::from("text")))
    }
    fn active_ticket(&self) -> u64 {
        self.ticket
    }
    fn finish(&mut self, ticket: u64, success: bool) {
        event(9);
        self.finish = Some((ticket, success));
    }
}

mod dynamic_colours {
    pub const DYNAMIC_PALETTE_WORDS: usize = 24;
}
mod raw {
    use super::*;
    pub unsafe fn read_int_array<const N: usize>(
        env: JNIEnv,
        a: JIntArray,
        label: &str,
    ) -> Option<[i32; N]> {
        event(1);
        assert_eq!((N, label), (24, "dynamic-palette"));
        (!a.is_null() && (*env).readable).then_some([-1; N])
    }
    pub fn throw_refusal(_: JNIEnv, msg: &str) {
        assert_eq!(msg, "refused");
        event(3);
    }
}
struct Session {
    snapshot: Snapshot,
    engine: Engine,
    clipboard: Writes,
    palette: i32,
}
impl Session {
    fn set_dynamic_palette(&mut self, words: &[i32]) -> Result<bool, &'static str> {
        event(2);
        assert_eq!(words, &[-1; 24]);
        match self.palette {
            -1 => Err("refused"),
            0 => Ok(false),
            _ => Ok(true),
        }
    }
}

fn main() {
    let (mut seed, mut stamp, mut failure, mut changed, mut threw) =
        (0x4ab620cba87f95c3_u64, 0, 0, 0, 0);
    let mut expected = Vec::new();
    for _ in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let mut vm = Vm {
            length: [-1, 0, 1, 1, 1, 2, i32::MAX, 1][seed as usize & 7],
            stamp: None,
            allocate: seed & 8 != 0,
            readable: seed & 16 != 0,
        };
        let mut s = Session {
            snapshot: Snapshot {
                header: Header {
                    session: 8,
                    generation: 7,
                },
            },
            engine: Engine((seed >> 5) as usize % 3),
            clipboard: Writes {
                ticket: seed,
                issue: seed & 128 != 0,
                finish: None,
            },
            palette: ((seed >> 8) % 4) as i32 - 1,
        };
        let handle = if seed & 3072 == 0 {
            0
        } else {
            ptr::addr_of_mut!(s) as i64
        };
        let array = if seed & 12288 == 0 {
            ptr::null_mut()
        } else {
            ptr::dangling_mut()
        };
        let null = ptr::null_mut();
        let text = unsafe {
            clipboard_entry::Java_exact_android_ClipboardNative_next(
                &mut vm, null, handle, -2, -1, array,
            )
        };
        let mut op = k::ah_clip_request(handle as u64, !array.is_null()).unwrap();
        let mut pending = s.engine.0;
        let mut ticket = None;
        let mut finish = None;
        while op != 0 && op != 10 {
            assert!(expected.len() < 20);
            expected.push(if op == 7 { 6 } else { op });
            let result = match op {
                1 => vm.length,
                2 | 4 => 0,
                3 => {
                    if pending > 0 {
                        pending -= 1;
                        1
                    } else {
                        0
                    }
                }
                5 => i32::from(s.clipboard.issue),
                6 | 7 => {
                    stamp += 1;
                    ticket = Some(seed as i64);
                    0
                }
                8 => i32::from(vm.allocate),
                9 => {
                    failure += 1;
                    finish = Some((seed, false));
                    0
                }
                _ => unreachable!(),
            };
            op = k::ah_clip_reply(op, result).unwrap();
        }
        check(&expected);
        expected.clear();
        assert_eq!(
            (!text.is_null(), vm.stamp, s.clipboard.finish),
            (op == 10, ticket, finish)
        );
        s.clipboard.finish = None;
        let success = (seed >> 16) as u8;
        unsafe {
            clipboard_entry::Java_exact_android_ClipboardNative_finish(
                &mut vm,
                null,
                handle,
                seed as i64,
                success,
            );
        }
        let ack = k::ah_clip_ack(handle as u64, success).unwrap();
        assert_eq!(s.clipboard.finish, (ack != 0).then_some((seed, ack == 2)));
        if ack != 0 {
            expected.push(9);
        }
        check(&expected);
        expected.clear();

        let value = unsafe {
            palette_entry::Java_exact_android_DynamicPaletteNative_setDynamicPalette(
                &mut vm, null, handle, array,
            )
        };
        op = k::ah_palette_request(handle as u64).unwrap();
        while op != 0 && op != 4 {
            assert!(expected.len() < 4);
            expected.push(op);
            let result = match op {
                1 => i32::from(vm.readable && !array.is_null()),
                2 => s.palette,
                3 => {
                    threw += 1;
                    0
                }
                _ => unreachable!(),
            };
            op = k::ah_palette_reply(op, result).unwrap();
        }
        check(&expected);
        expected.clear();
        assert_eq!(value, u8::from(op == 4));
        changed += u32::from(op == 4);
    }
    println!("1000000 {stamp} {failure} {changed} {threw}");
}
