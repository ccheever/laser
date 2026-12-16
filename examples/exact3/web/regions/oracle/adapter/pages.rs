// Bound *each* ABI call, never the complete String. Host indices retain
// usize width. K receives only page-relative u32 extents and u64 offsets.
const REGION_PAGE: usize = 64 * 1024;

fn region_large(fields: &[&str]) -> bool {
    fields.iter().fold(0usize, |n, s| n.saturating_add(s.len())) > REGION_PAGE
}

fn region_slots(source: &str, kernel: &str, data: &str, hints: &str,
                row: Option<&str>, redirects: bool) -> Result<String, String> {
    let mut result = String::new();
    let mut scan = [0u64; 5];
    let mut field = [0; 32];
    let mut cut = 0;
    loop {
        let mut offset = 0;
        let id = loop {
            let rest = &source.as_bytes()[offset..];
            let width = rest.len().min(REGION_PAGE);
            let page = &rest[..rest.len().min(width + 32)];
            let rc = regions_k::web_regions_slots(page, offset as u64, width as u32, row.is_some(),
                redirects, !hints.is_empty(), width == rest.len(), &mut scan, &mut field).unwrap();
            if rc != 7 { break rc; }
            assert!(width < rest.len());
            offset += width;
        };
        if id == 0 { break; }
        if id < 0 {
            return Err(write_k(|dst| regions_k::web_regions_loader_error((-id) as u32, dst)).unwrap());
        }
        result.push_str(&source[cut..(scan[2]-1) as usize]);
        result.push_str(match id {
            1 => data,
            2 => row.unwrap(),
            3 => kernel,
            4 => hints,
            n => std::str::from_utf8(&field[..(n-5) as usize]).unwrap(),
        });
        cut = scan[3] as usize;
        scan[0] = scan[3];
        scan[1..4].fill(0);
    }
    result.push_str(&source[cut..]);
    Ok(result)
}

fn region_options(template: &str, flags: u32) -> String {
    let mut source = template.as_bytes().to_vec();
    let mut page = vec![0; REGION_PAGE];
    for pass in 0..5 {
        let mut state = [0; 2];
        let mut rest = source.as_slice();
        let mut next = Vec::with_capacity(source.len());
        loop {
            let width = rest.len().min(REGION_PAGE);
            let last = width == rest.len();
            let n = regions_k::web_regions_options(&rest[..rest.len().min(width+32)], pass, flags,
                width as u32, last, &mut state, &mut page).unwrap();
            next.extend_from_slice(&page[..usize::try_from(n).expect("route alternative")]);
            if last { break; }
            assert!(state[1] >= width as u32);
            rest = &rest[state[1] as usize..];
        }
        source = next;
    }
    String::from_utf8(source).unwrap()
}

#[derive(Default)]
struct RegionWriter {
    text: String,
    page: Vec<u8>,
}
impl RegionWriter {
    fn emit(&mut self, tag: u32, relation: u32, bits: u64, mut s: &str) {
        let mut state = [0; 2];
        let mut first = 1;
        loop {
            let mut end = s.len().min(REGION_PAGE);
            while !s.is_char_boundary(end) { end -= 1; }
            let edges = first | (if end == s.len() { 2 } else { 0 });
            let extent = 64 + 6 * end;
            if self.page.len() < extent { self.page.resize(extent, 0); }
            let len = regions_k::web_regions_piece(tag, relation, edges, bits, &s.as_bytes()[..end],
                &mut state, &mut self.page).unwrap();
            self.text.push_str(std::str::from_utf8(&self.page[..usize::try_from(len).unwrap()]).unwrap());
            if end == s.len() { break; }
            first = 0;
            s = &s[end..];
        }
    }
}

fn region_boot(kernel: &str, manifest: &str, hints: &str, capture: &str, press: bool, flags: u32)
    -> Result<String, String> {
    let frame = write_k(|dst| regions_k::web_regions_skeleton(press, !hints.is_empty(), flags, dst, &mut [0]))?;
    let mut writer = RegionWriter::default();
    let mut start = 0;
    for (i, c) in frame.bytes().enumerate() {
        if !(1..=4).contains(&c) { continue; }
        writer.text.push_str(&frame[start..i]);
        if c == 4 { writer.emit(3, 0, 0, kernel); }
        else { writer.text.push_str([capture, manifest, hints][c as usize-1]); }
        start = i+1;
    }
    writer.text.push_str(&frame[start..]);
    Ok(writer.text)
}
