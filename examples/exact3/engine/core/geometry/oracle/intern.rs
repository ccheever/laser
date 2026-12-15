use exact_core::{
    layout_seam::{Constraints, LayoutKind},
    vm::LayoutProgram,
};
pub fn collect() {
    let mut program = LayoutProgram::new(Constraints::new(320, 640));
    let mut data = Vec::new();
    let mut inputs = vec![];
    for i in 0..151 {
        let t = [
            "", "a", "i", "q", "a", "a\0", "iu", "é", "Α", "e", "😀", "中", "b", "a ", "b ",
        ][(i * 7) % 15];
        inputs.push(t);
        program.push(LayoutKind::Text, None, t, &[]).unwrap();
    }
    let bytes = program.compile().unwrap();
    let word = |i: usize| u32::from_le_bytes(bytes[i..i + 4].try_into().unwrap()) as usize;
    let code = 20 + word(8) + word(12);
    for (i, t) in inputs.iter().enumerate() {
        data.extend([t.len() as u8, word(code + 10 * i + 1) as u8]);
        data.extend(t.as_bytes());
    }
    std::fs::write("intern.bin", data).unwrap();
}
