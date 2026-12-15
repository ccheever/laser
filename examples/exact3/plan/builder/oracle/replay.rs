include!(env!("BUILDER_BINDINGS"));
use std::path::PathBuf;

fn word(data: &mut &[u8]) -> u32 {
    let v = u32::from_le_bytes(data[..4].try_into().unwrap());
    *data = &data[4..];
    v
}

fn block<'a>(data: &mut &'a [u8]) -> &'a [u8] {
    let n = word(data) as usize;
    let (b, rest) = data.split_at(n);
    *data = rest;
    b
}

fn main() {
    let root = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "format-inputs".into()));
    let mut counts = [0; 12];
    for group in ["format", "query", "list_maxima"] {
        for entry in root.join(group).read_dir().unwrap() {
            let path = entry.unwrap().path();
            if !path.to_string_lossy().ends_with(".builder") {
                continue;
            }
            let input = std::fs::read(&path).unwrap();
            let mut data = input.as_slice();
            let mut step = 0;
            while !data.is_empty() {
                step += 1;
                let op = data[0];
                data = &data[1..];
                let arg = block(&mut data);
                let id = word(&mut data);
                let len = word(&mut data);
                let before = block(&mut data);
                let after = block(&mut data);
                let mut image = [0u8; 2048];
                let mut result = [0u32; 3];
                let tag = ffi::plan_builder_step(op, arg, before, &mut image, &mut result).unwrap();
                assert_eq!(tag, 0, "{path:?} step {step} op {op}");
                assert_eq!(result, [id, len, after.len() as u32], "{path:?} step {step} op {op}");
                assert_eq!(&image[..after.len()], after, "{path:?} step {step} op {op}");
                counts[op as usize] += 1;
            }
        }
    }
    println!("{counts:?}");
}
