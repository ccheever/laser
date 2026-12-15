use contract_lower::SurfaceType;

pub fn count(dst: &mut Vec<u8>, n: usize) {
    dst.extend(u32::try_from(n).unwrap().to_le_bytes());
}
pub fn bytes(dst: &mut Vec<u8>, data: &[u8]) {
    count(dst, data.len());
    dst.extend(data);
}
pub fn wire(args: &[SurfaceType]) -> Vec<u8> {
    use SurfaceType::*;
    fn append(dst: &mut Vec<u8>, ty: &SurfaceType) {
        match ty {
            Number => dst.push(0),
            String => dst.push(1),
            Enum(words) => {
                dst.push(2);
                count(dst, words.len());
                for word in words {
                    bytes(dst, word.as_bytes());
                }
            }
            Bool => dst.push(3),
            Unit => dst.push(4),
            Option => dst.push(5),
            List(row) => {
                dst.push(6);
                append(dst, row);
            }
            Record(fields) => {
                dst.push(7);
                count(dst, fields.len());
                for (name, item) in fields {
                    bytes(dst, name.as_bytes());
                    append(dst, item);
                }
            }
            NestedRecord => dst.push(8),
            NestedList => dst.push(9),
            Action => dst.push(10),
            Unknown => dst.push(11),
        }
    }
    let mut dst = Vec::new();
    for ty in args {
        append(&mut dst, ty);
    }
    dst
}

// Preserve non-UTF-8 component bytes and the host's component boundaries.
pub fn components(path: &std::path::Path) -> Vec<u8> {
    let mut fields = Vec::new();
    for component in path.components() {
        bytes(&mut fields, component.as_os_str().as_encoded_bytes());
    }
    fields
}
