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
        return Err(source_message(2, &key(file), 0));
    }
    let end = k::web_records_path_end(raw(file), offset as u32, true).unwrap();
    Ok(key(Path::new(std::ffi::OsStr::from_bytes(
        &raw(file)[offset as usize..end as usize],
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

fn source_message(code: u32, name: &str, node: usize) -> String {
    String::from_utf8(crate::diagnostic::bytes(|dst| {
        k::web_records_source_message(code, name.as_bytes(), node as u64, dst)
    }))
    .unwrap()
}
struct Snapshot<'a> {
    names: Vec<u8>,
    texts: Vec<&'a str>,
}
impl<'a> Snapshot<'a> {
    fn new(map: &'a contract::SourceMap) -> Self {
        let mut names = vec![];
        let mut texts = vec![];
        for (path, text) in map.compiled_sources() {
            let name = raw(path);
            names.extend(u32::try_from(name.len()).unwrap().to_le_bytes());
            names.extend(name);
            texts.push(text);
        }
        Self { names, texts }
    }
    fn index(&self, file: &Path) -> Result<usize, String> {
        usize::try_from(k::web_records_source(&self.names, raw(file)).unwrap())
            .map_err(|_| source_message(1, "", 0))
    }
}
fn source<'a>(map: &'a contract::SourceMap, file: &Path) -> Result<&'a str, String> {
    let table = Snapshot::new(map);
    Ok(table.texts[table.index(file)?])
}
pub(crate) struct NodeRanges<'a> {
    map: &'a contract::SourceMap,
    table: Snapshot<'a>,
    files: Vec<Lines<'a>>,
}
impl<'a> NodeRanges<'a> {
    pub(crate) fn new(map: &'a contract::SourceMap) -> Self {
        let table = Snapshot::new(map);
        let files = table.texts.iter().map(|text| Lines::new(text)).collect();
        Self { map, table, files }
    }
    pub(crate) fn range(&mut self, node: usize, app: &Path) -> Result<Range, String> {
        let (file, at) = node_span(self.map, node)?;
        let slot = self.table.index(file)?;
        Ok(self.files[slot].range(display(file, app)?, at))
    }
}
