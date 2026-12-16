#[link(name = "sfl", kind = "static")]
extern "C" {
    fn laser_sfl_default_kept(file: u32, output: &mut bool) -> u32;
    fn laser_sfl_step(retire: bool, previous: u32, failed: bool, output: &mut u32) -> u32;
}
fn kept_by_default(file: FileNumber) -> bool {
    let mut kept = false;
    assert_eq!(unsafe { laser_sfl_default_kept(file, &mut kept) }, 0);
    kept
}
fn drive<H: NativeNames>(
    host: &mut H,
    from: &H::Name,
    to: &H::Name,
    retire: bool,
) -> Result<(), H::Error> {
    let mut last = 0;
    let mut reply = Ok(());
    loop {
        let mut command = 0;
        assert_eq!(
            unsafe { laser_sfl_step(retire, last, reply.is_err(), &mut command) },
            0
        );
        last = command & 255;
        let name = if command >> 8 == 1 { from } else { to };
        reply = match last {
            0 | 255 => return reply,
            1 => host.sync_file(name),
            2 => host.rename(name, to),
            3 => host.sync_parent(name),
            4 => host.unlink(name),
            _ => unreachable!(),
        };
    }
}
pub fn publish_name<H: NativeNames>(
    host: &mut H,
    from: &H::Name,
    to: &H::Name,
) -> Result<(), H::Error> {
    drive(host, from, to, false)
}
pub fn retire_name<H: NativeNames>(host: &mut H, name: &H::Name) -> Result<(), H::Error> {
    drive(host, name, name, true)
}
#[repr(C)]
struct Reason(*const u8, u32);
extern "C" {
    fn laser_sfl_equal(a: u32, b: u32, x: Reason, y: Reason, ok: &mut bool) -> u32;
}
impl PartialEq for Refusal {
    fn eq(&self, other: &Self) -> bool {
        fn parts(e: &Refusal) -> (u32, &str) {
            let (tag, bytes) = match e {
                Refusal::NotFound => (1, ""),
                Refusal::ShortRead => (2, ""),
                Refusal::NoSpace => (3, ""),
                Refusal::Host(s) => (4, s.as_str()),
                Refusal::AccessDenied(s) => (5, s.as_str()),
            };
            (tag, bytes)
        }
        fn take(s: &mut &str) -> Reason {
            let (part, rest) = s.split_at(s.floor_char_boundary(65536));
            *s = rest;
            Reason(part.as_ptr(), part.len() as u32)
        }
        let (a, mut x) = parts(self);
        let (b, mut y) = parts(other);
        loop {
            let mut ok = false;
            assert_eq!(
                unsafe { laser_sfl_equal(a, b, take(&mut x), take(&mut y), &mut ok) },
                0
            );
            if !ok || (x.is_empty() && y.is_empty()) {
                return ok;
            }
        }
    }
}
