// K decodes and patches the jump operands. Rust owns the page loans and
// assembles the caller's Vec or String. No ABI slice spans the whole input.
const PAGE: usize = 4096;

fn page_error(code: u32, base: u64, detail: u64) -> String {
    let mut buf = [0; 128];
    let used = k::cp_region_cases_error(code, base, detail, &mut buf).unwrap();
    String::from_utf8(buf[..used as usize].to_vec()).unwrap()
}

fn page_rows(bytes: &[u8], width: usize) -> Result<Vec<Vec<u64>>, String> {
    let mut pages = Vec::new();
    let mut base = 0;
    let mut count = 0;
    // The longest Format 7 instruction has a tag and ten operand bytes.
    loop {
        let rest = &bytes[base..];
        let input = &rest[..rest.len().min(width * 11)];
        let mut page = vec![0; 3 * width.min(input.len())];
        let mut used = [0];
        let reply = k::cp_region_cases_decode(base as u64, input, &mut page, &mut used).unwrap();
        if reply >> 32 != 0 {
            return Err(page_error((reply >> 32) as u32, base as u64, reply & 0xffff_ffff));
        }
        page.truncate(3 * usize::try_from(reply).unwrap());
        count += reply;
        pages.push(page);
        base += used[0] as usize;
        if base == bytes.len() {
            break;
        }
        assert_eq!(usize::try_from(reply).unwrap(), width);
    }
    for page in 0..pages.len() {
        let mut state = [0; 5];
        loop {
            match k::cp_region_cases_resolve(bytes.len() as u64, count, &mut pages[page], &mut state).unwrap() {
                0 => break,
                1 => {
                    let index = usize::try_from(state[3]).unwrap();
                    state[4] = pages[index / width][3 * (index % width)];
                }
                code => return Err(page_error(code, 0, state[4])),
            }
        }
    }
    Ok(pages)
}

fn page_text(pages: &[Vec<u64>]) -> String {
    let mut out = Vec::new();
    for (i, page) in pages.iter().enumerate() {
        let start = out.len();
        out.resize(start + 128 + page.len() / 3 * 160, 0);
        let n = k::cp_region_cases_emit(i == 0, i + 1 == pages.len(), page, &mut out[start..]).unwrap();
        assert_eq!(n >> 32, 0);
        out.truncate(start + usize::try_from(n).unwrap());
    }
    String::from_utf8(out).unwrap()
}
