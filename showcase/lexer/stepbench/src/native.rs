// @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — startup checks the bytes actually executed
use lexer_common::Token;

include!(concat!(env!("OUT_DIR"), "/expected.rs"));

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Result {
    pub cursor: usize,
    pub flag: u64,
}

pub type Step = unsafe extern "C" fn(*const u8, usize, *mut Token, u32, usize) -> Result;

extern "C" {
    pub fn stepbench_proved1(
        src: *const u8,
        p: usize,
        out: *mut Token,
        line: u32,
        ls: usize,
    ) -> Result;
    pub fn stepbench_proved2(
        src: *const u8,
        p: usize,
        out: *mut Token,
        line: u32,
        ls: usize,
    ) -> Result;
    pub fn stepbench_armb(
        src: *const u8,
        p: usize,
        out: *mut Token,
        line: u32,
        ls: usize,
    ) -> Result;
    pub fn stepbench_empty(
        src: *const u8,
        p: usize,
        out: *mut Token,
        line: u32,
        ls: usize,
    ) -> Result;
    static ident_step_image: u32;
    static laser_ident_step2: u32;
}

pub const ARMS: [(&str, Step); 3] = [
    ("proved-1", stepbench_proved1),
    ("proved-2", stepbench_proved2),
    ("armb-step", stepbench_armb),
];

#[no_mangle]
#[inline(never)]
pub unsafe extern "C" fn stepbench_armb_body(
    src: *const u8,
    p: usize,
    out: *mut Token,
    line: u32,
    ls: usize,
) -> Result {
    let (cursor, flag) = lexer_arm_b::ident_step(src, p, out, line, ls);
    Result { cursor, flag }
}

pub fn verify_images() {
    for (name, start, expected) in [
        ("proved-1", &raw const ident_step_image, WORDS_1),
        ("proved-2", &raw const laser_ident_step2, WORDS_2),
    ] {
        let actual = unsafe { std::slice::from_raw_parts(start, expected.len()) };
        assert_eq!(actual, expected, "linked image differs: {name}");
        eprintln!(
            "PASS {name}: {} linked words equal Lean encoding",
            expected.len()
        );
    }
}
