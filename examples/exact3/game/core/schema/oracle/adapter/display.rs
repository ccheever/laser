        let (code, name, other, first, second) = match *self {
            Self::InitialContent(ref e) => return crate::content::display(e, f),
            Self::DuplicateList { name } => (3, name, "", 0, 0),
            Self::DuplicateId { name, other } => (4, name, other, 0, 0),
            Self::DerivedReadsNothing { name } => (5, name, "", 0, 0),
            Self::DerivedReadsUnknown { name, id } => (6, name, "", id, 0),
            Self::DuplicateCapability { name, first, second } => {
                (7, name, "", first as u64, second as u64)
            }
            Self::Content { id, why } => (8, "", why, id, 0),
            Self::Shape { what } => (14, "", what, 0, 0),
            Self::Pause { field, why } => (15, field, why, 0, 0),
        };
        let mut scratch = [0; 512];
        let mut long;
        let size = name.len() + other.len() + 256;
        let dst = if size <= scratch.len() {
            &mut scratch[..]
        } else {
            long = vec![0; size];
            &mut long[..]
        };
        let n = crate::gc::gc_schema_message(
            code, name.as_bytes(), other.as_bytes(), first, second, dst
        ).map_err(|_| fmt::Error)?;
        let bytes = dst.get(..n as usize).ok_or(fmt::Error)?;
        f.write_str(std::str::from_utf8(bytes).map_err(|_| fmt::Error)?)
