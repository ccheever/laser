use contract_syntax::StyleDecl;

fn field(bytes: &mut Vec<u8>, name: &str) {
    bytes.extend(u32::try_from(name.len()).unwrap().to_le_bytes());
    bytes.extend(name.as_bytes());
}
pub fn encode<'a>(
    keys: impl Iterator<Item = &'a String>,
    styles: &[StyleDecl],
) -> (Vec<u8>, Vec<u8>) {
    let mut existing = Vec::new();
    for key in keys {
        field(&mut existing, key);
    }
    let mut decls = Vec::new();
    for s in styles {
        decls.extend(u32::try_from(s.params.len()).unwrap().to_le_bytes());
        field(&mut decls, &s.name);
    }
    (existing, decls)
}

pub fn index(classes: &Classes, decls: &[u8], cursor: &mut [u32; 4]) -> Option<(usize, u32)> {
    let code = cl_ffi::cl_styles_class_index(&classes.index, &classes.arena, decls, cursor).unwrap();
    crate::tags::record("class_index");
    match code {
        0 => None,
        1 => Some((cursor[1] as usize, cursor[2])),
        _ => panic!("invalid class declaration or registry"),
    }
}

pub fn publish(s: &StyleDecl, duplicate: u32, omitted: usize) -> (u32, Option<crate::LowerError>) {
    let mut dst = vec![0; s.name.len() + 64];
    let code = cl_ffi::cl_styles_class_publish(
        s.name.as_bytes(),
        duplicate,
        u32::try_from(omitted).unwrap(),
        &mut dst,
    )
    .unwrap();
    crate::tags::record("class_publish");
    let action = (code >> 32) as u32;
    assert!(matches!(action, 1 | 2));
    let n = code as u32 as usize;
    let error = (n != 0).then(|| {
        let (id, message) = std::str::from_utf8(&dst[..n])
            .unwrap()
            .split_once('\0')
            .unwrap();
        assert_eq!(id, "lower-style-duplicate");
        crate::LowerError {
            id: "lower-style-duplicate",
            message: message.into(),
            span: s.span,
        }
    });
    (action, error)
}
