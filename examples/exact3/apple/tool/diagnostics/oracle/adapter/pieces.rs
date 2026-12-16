// Child streams stay in Rust storage, read in windows of at most PIECE
// bytes so that every K loan keeps u32 lengths (3 * PIECE < 2^32). K picks
// every cut, decodes every piece, counts whitespace at both ends and scans
// for kill(1)'s refusal; Rust copies bytes in the order K's reply names.
pub const PIECE: usize = 1 << 28;

fn piece_cuts(bytes: &[u8], piece: usize) -> Vec<usize> {
    let mut cuts = vec![0];
    let mut at = 0;
    while at < bytes.len() {
        let window = &bytes[at..bytes.len().min(at + piece)];
        let cut = diag_k::at_lossy_cut(window, at + window.len() == bytes.len()).unwrap();
        assert!(cut != 0 && cut != u32::MAX, "K refused a {}-byte window", window.len());
        at += cut as usize;
        cuts.push(at);
    }
    cuts
}

pub fn lossy_in(bytes: &[u8], piece: usize) -> String {
    let mut text = Vec::with_capacity(bytes.len());
    let mut d = Vec::new();
    for w in piece_cuts(bytes, piece).windows(2) {
        let part = &bytes[w[0]..w[1]];
        d.resize(3 * part.len(), 0);
        let n = diag_k::at_lossy(part, &mut d).unwrap();
        assert_ne!(n, u32::MAX);
        text.extend_from_slice(&d[..n as usize]);
    }
    String::from_utf8(text).unwrap()
}

fn trim_count(s: &[u8], back: bool) -> usize {
    let n = diag_k::at_trim_count(s, back).unwrap();
    assert_ne!(n, u32::MAX);
    n as usize
}

pub fn trim_in(text: &str, piece: usize) -> &str {
    let bytes = text.as_bytes();
    let cuts = piece_cuts(bytes, piece);
    let mut front = bytes.len();
    for w in cuts.windows(2) {
        let n = trim_count(&bytes[w[0]..w[1]], false);
        if n < w[1] - w[0] {
            front = w[0] + n;
            break;
        }
    }
    let mut back = front;
    for w in cuts.windows(2).rev() {
        if w[1] <= front {
            break;
        }
        let lo = w[0].max(front);
        let n = trim_count(&bytes[lo..w[1]], true);
        if n < w[1] - lo {
            back = w[1] - n;
            break;
        }
    }
    &text[front..back]
}

pub fn gone_in(message: &str, piece: usize) -> u64 {
    let mut state = 0;
    for chunk in message.as_bytes().chunks(piece) {
        state = diag_k::at_gone_step(state, chunk).unwrap();
        assert_ne!(state, u32::MAX);
    }
    diag_k::at_gone(state).unwrap() as u64
}

pub fn assemble(segments: &serde_json::Value, out: &str, err: &str, piece: usize) -> String {
    let mut message = String::new();
    for segment in segments.as_array().unwrap() {
        match (segment.as_str(), segment.as_u64()) {
            (Some(text), _) => message.push_str(text),
            (_, Some(1)) => message.push_str(out),
            (_, Some(2)) => message.push_str(err),
            (_, Some(3)) => message.push_str(trim_in(out, piece)),
            _ => unreachable!("segment {segment}"),
        }
    }
    message
}

/// A reply of at_run: rank and message, with rank 5 settled by the scan.
pub fn settle(reply: &serde_json::Value, out: &str, err: &str, piece: usize) -> (u64, String) {
    let mut message = assemble(&reply[1], out, err, piece);
    let mut rank = reply[0].as_u64().unwrap();
    if rank == 5 {
        rank = gone_in(&message, piece);
        if rank == 0 {
            message.clear();
        }
    }
    (rank, message)
}

// An artifact is hashed as it is read: each full window of `piece` bytes
// (a multiple of 64) goes to at_digest_step, and the final short window is
// returned for at_artifact, which finishes the digest and counts the size.
pub fn digest_in(read: &mut impl std::io::Read, piece: usize) -> std::io::Result<([u32; 10], Vec<u8>)> {
    let mut state = [0u32; 10];
    let mut window = vec![0; piece];
    loop {
        let mut filled = 0;
        while filled < piece {
            match read.read(&mut window[filled..]) {
                Ok(0) => break,
                Ok(n) => filled += n,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        }
        if filled < piece {
            window.truncate(filled);
            return Ok((state, window));
        }
        let n = diag_k::at_digest_step(&mut state, &window).unwrap();
        assert_eq!(n, 0, "K refused a {piece}-byte digest window");
    }
}
