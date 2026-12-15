use crate::{Seed, Seeds};

pub fn adler32(data: &[u8]) -> u32 {
    ab_bridge::ab_adler32(data).unwrap()
}

pub fn zlib(data: &[u8], expect: usize, seeds: Seeds) -> Result<Vec<u8>, &'static str> {
    let mut bytes = Vec::new();
    loop {
        let code = ab_bridge::ab_zlib(data, expect as u64, seeds.has(Seed::ChecksumsUnchecked), &mut bytes).unwrap();
        match code {
            0 => return Ok(bytes),
            17 => bytes.resize(expect, 0),
            n => return Err(ERRORS[n as usize]),
        }
    }
}

const ERRORS: &[&str] = &[
    "",
    "its compressed data ends before its pixels do",
    "a Huffman table has more codes than its lengths allow",
    "a code its Huffman table does not hold",
    "its compressed data is not a zlib stream",
    "its compressed data names a preset dictionary",
    "a deflate block of the reserved type",
    "its compressed data's checksum is not its data's",
    "a stored block's length is not its complement's",
    "its compressed data holds more than its pixels",
    "a dynamic block with too many codes",
    "a length repeated before any length",
    "a dynamic block's lengths run past its codes",
    "a dynamic block with no end code",
    "a length code past the table",
    "a distance code past the table",
    "a distance back past the start of its data",
];
