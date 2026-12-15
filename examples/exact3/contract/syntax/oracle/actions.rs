// Inputs come from the Rust captures replayed in actions.js. Compare
// every initialized byte, including tree links and both event logs.
include!(env!("K_ACTION_ABI"));

fn take<'a>(input: &mut &'a [u8], n: usize) -> &'a [u8] {
    let (a, b) = input.split_at(n);
    *input = b;
    a
}

fn word(input: &mut &[u8]) -> u32 {
    u32::from_le_bytes(take(input, 4).try_into().unwrap())
}

fn compare(input: &mut &[u8], words: &[u32]) {
    for &w in words {
        assert_eq!(word(input), w);
    }
}

fn main() {
    let stream = std::fs::read("actions.bin").unwrap();
    let mut input = stream.as_slice();
    let mut seen = 0;
    while !input.is_empty() {
        let n = word(&mut input);
        let depth = word(&mut input);
        let origin = word(&mut input);
        let src = take(&mut input, n as usize);
        let mut tokens = [0; 4096];
        let mut text = [0; 2048];
        let mut stack = [0; 4096];
        let lexed = cs_lex(
            src,
            1,
            1,
            origin,
            0,
            &mut [0; 4096],
            &mut tokens,
            &mut [0; 128],
            &mut text,
            &mut stack,
        )
        .unwrap();
        assert_eq!((lexed.status, lexed.errors), (0, 0));
        let mut state = [0; 24];
        state[1] = lexed.count;
        state[7] = 1;
        state[8] = depth;
        let mut rows = [0; 2048];
        let mut cells = [0; 2048];
        let mut ranges = [0; 1024];
        let mut kinds = [0; 512];
        let mut edges = [0; 1024];
        let mut buf = [0; 4096];
        let mut side = [0; 1024];
        let mut events = [0; 1024];
        let mut msg = [0; 2048];
        let mut maps = [0; 1024];
        let parse = if origin == 87 { cs_p_action_line } else { cs_p_action };
        let r = parse(
            &tokens,
            &text,
            &[],
            &[],
            &mut state,
            &mut rows,
            &mut cells,
            &mut ranges,
            &mut kinds,
            &mut edges,
            &mut buf,
            &mut stack,
            &mut side,
            &mut events,
            &mut msg,
            &mut maps,
        )
        .unwrap();
        compare(&mut input, &[r.status, r.value]);
        compare(&mut input, &state);
        let size = state.map(|w| w as usize);
        compare(&mut input, &rows[..size[16] * 4]);
        for v in &cells[..size[17]] {
            assert_eq!(take(&mut input, 8), v.to_le_bytes());
        }
        compare(&mut input, &ranges[..size[18] * 2]);
        assert_eq!(take(&mut input, size[18]), &kinds[..size[18]]);
        compare(&mut input, &edges[..size[19]]);
        assert_eq!(take(&mut input, size[20]), &buf[..size[20]]);
        compare(&mut input, &side[..size[9] * 4]);
        compare(&mut input, &events[..size[7] * 4]);
        assert_eq!(take(&mut input, size[14]), &msg[..size[14]]);
        compare(&mut input, &maps[..size[21] * 4]);
        seen += 1;
    }
    assert_eq!(seen, 293);
    println!("{seen} native statement traces matched");
}
