use std::os::unix::ffi::OsStrExt;
use web_records_k::ffi as k;
fn raw(p: &Path) -> &[u8] {
    p.as_os_str().as_bytes()
}

pub(crate) fn key(file: &Path) -> Cow<'_, str> {
    let bytes = crate::diagnostic::bytes(|dst| k::web_records_key(raw(file), false, dst));
    Cow::Owned(String::from_utf8(bytes).unwrap())
}

fn display<'a>(file: &'a Path, app: &Path) -> Result<Cow<'a, str>, String> {
    let offset = k::web_records_path(raw(app), raw(file), true).unwrap();
    if offset < 0 {
        return Err(format!(
            "Source {} lies outside the app tree",
            file.display()
        ));
    }
    Ok(key(Path::new(std::ffi::OsStr::from_bytes(
        &raw(file)[offset as usize..],
    ))))
}

fn unpack(file: String, [start, end, line, column]: [u64; 4]) -> Range {
    Range {
        file,
        start: start as usize,
        end: end as usize,
        line: line as usize,
        column: column as usize,
    }
}

pub(crate) fn location(
    map: &contract::SourceMap,
    file: &Path,
    [line, col, last, stop]: [u32; 4],
    app: &Path,
) -> Result<Range, String> {
    let text = source(map, file)?;
    let mut row = [0; 4];
    assert!(k::web_records_location(text.as_bytes(), line, col, last, stop, &mut row).unwrap());
    Ok(unpack(display(file, app)?.into_owned(), row))
}

struct Lines<'a> {
    text: &'a str,
    starts: Vec<u32>,
}
impl<'a> Lines<'a> {
    fn new(text: &'a str) -> Self {
        let mut starts = vec![0; text.len() + 1];
        let n = k::web_records_lines(text.as_bytes(), &mut starts).unwrap();
        starts.truncate(usize::try_from(n).unwrap());
        Self { text, starts }
    }
    fn range(&self, file: impl Into<String>, [line, col, last, stop]: [u32; 4]) -> Range {
        let mut row = [0; 4];
        assert!(k::web_records_indexed(
            self.text.as_bytes(),
            &self.starts,
            line,
            col,
            last,
            stop,
            &mut row
        )
        .unwrap());
        unpack(file.into(), row)
    }
}
