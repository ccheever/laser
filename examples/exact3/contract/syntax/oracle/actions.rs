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
    parser_loans();
    let stream = std::fs::read("actions.bin").unwrap();
    let mut input = stream.as_slice();
    let projections = std::fs::read("leased.bin").unwrap();
    let mut expected = projections.as_slice();
    let mut leases = 0;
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
        if r.status == 0 {
            let count = word(&mut expected) as usize;
            let mut view = vec![0; count];
            let used = cs_p_tree_view(
                r.value,
                &rows[..size[16] * 4],
                &cells[..size[17]],
                &ranges[..size[18] * 2],
                &kinds[..size[18]],
                &edges[..size[19]],
                &buf[..size[20]],
                &mut view,
            ).unwrap();
            assert_eq!(used as usize, count);
            compare(&mut expected, &view);
            leases += 1;
        }
        seen += 1;
    }
    assert!(expected.is_empty());
    assert_eq!(leases, 120);
    println!("{leases} native syntax leases matched");
    assert_eq!(seen, 293);
    println!("{seen} native statement traces matched");
}

// Exercise sibling calls with an edited session and two typed arenas
// using the same inputs as the freestanding session.js replay.
fn parser_loans() {
    let mut state = [0; 9];
    let request = cs_p_file_request(false, 17, 8, 5, &mut state).unwrap();
    assert_eq!(request, 2);
    assert_eq!(
        cs_p_session_finish(request, 6, 9, 3, 4, false, &mut state).unwrap(),
        6
    );
    assert_eq!(state, [17, 8, 6, 6, 5, u32::MAX, 3, 4, 1]);
    let changes = [2, 2, 2, 4, 1, 2, 1, 2, 1, 1, 2, 1, 2, 1, 1];
    let mut dst = [0; 10];
    let n = cs_p_apply_optional("é\r\nabcd".as_bytes(), &changes, b"x12", &mut dst).unwrap();
    assert_eq!(&dst[..n as usize], "é\r\n12axd".as_bytes());
    let keys = [
        7, 3, 5, 12, 1, 2, 3, 99, 1, 4,
        6, 3, 5, 12, 1, 2, 3, 99, 1, 4,
        7, 3, 5, 12, 1, 2, 3, 99, 2, 4,
        7, 3, 5, 12, 0, 2, 3, 99, 1, 4,
    ];
    let mut values = [0; 20];
    let map = cs_p_margin_map(b"abc\r\ndef", &keys, &mut [0; 4], &mut values, &mut dst).unwrap();
    assert_eq!((map.status, map.value), (0, 2));
    assert_eq!(&values[..10], &[1, 1, 4, 2, 4, 0, 2, 4, 4, 10]);
    assert_eq!(&dst, b"bcbcbc\ndef");
    println!("native session loans matched");
}
