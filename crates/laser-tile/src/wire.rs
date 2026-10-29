//! File bindings use little-endian element encodings, never a Rust struct ABI.
use crate::*;

pub fn buffer_bytes(buffer: &Buffer) -> Vec<u8> {
    match buffer {
        Buffer::F32(v) => v.iter().flat_map(|x| x.to_bits().to_le_bytes()).collect(),
        Buffer::F16(v) | Buffer::BF16(v) => v.iter().flat_map(|x| x.to_le_bytes()).collect(),
        Buffer::I32(v) => v.iter().flat_map(|x| x.to_le_bytes()).collect(),
        Buffer::U8(v) => v.clone(),
        Buffer::Q4B32(v) => v.iter().flat_map(|x| x.to_bytes()).collect(),
    }
}

pub fn buffer_from_bytes(element: ElementType, bytes: &[u8]) -> Result<Buffer> {
    let width = match element {
        ElementType::F32 | ElementType::I32 => 4,
        ElementType::F16 | ElementType::BF16 => 2,
        ElementType::U8 => 1,
        ElementType::Q4B32 => 18,
    };
    if !bytes.len().is_multiple_of(width) {
        return Err(Diagnostic::new(
            "E_BINDING",
            format!(
                "{element} file length {} is not a multiple of {width}",
                bytes.len()
            ),
        ));
    }
    Ok(match element {
        ElementType::F32 => Buffer::F32(
            bytes
                .as_chunks::<4>()
                .0
                .iter()
                .map(|b| f32::from_bits(u32::from_le_bytes(*b)))
                .collect(),
        ),
        ElementType::F16 => Buffer::F16(
            bytes
                .as_chunks::<2>()
                .0
                .iter()
                .map(|b| u16::from_le_bytes(*b))
                .collect(),
        ),
        ElementType::BF16 => Buffer::BF16(
            bytes
                .as_chunks::<2>()
                .0
                .iter()
                .map(|b| u16::from_le_bytes(*b))
                .collect(),
        ),
        ElementType::I32 => Buffer::I32(
            bytes
                .as_chunks::<4>()
                .0
                .iter()
                .map(|b| i32::from_le_bytes(*b))
                .collect(),
        ),
        ElementType::U8 => Buffer::U8(bytes.into()),
        ElementType::Q4B32 => Buffer::Q4B32(
            bytes
                .as_chunks::<18>()
                .0
                .iter()
                .map(|b| Q4Block::from_bytes(*b))
                .collect(),
        ),
    })
}
