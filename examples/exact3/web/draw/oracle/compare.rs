mod events {
    include!(concat!(env!("TMPDIR"), "/replace.rs"));
}
include!(concat!(env!("TMPDIR"), "/turn.rs"));
mod k {
    include!(concat!(env!("TMPDIR"), "/webdraw.rs"));
}

fn main() {
    let mut seed = 0x9e3779b9u32;
    let mut counts = [0usize; 2];
    let mut dst = [0u8; 512];
    let hooks = [RUNTIME_HOOK, END_HOOK, TURN_HOOKS[0].0, TURN_HOOKS[1].0];
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mode = (i % 3) as u8;
        let script = ["", "λ🦀", "/*draw.end*/", "a\0\n"][(seed >> 30) as usize];
        let mut source = format!("{seed}λ");
        for j in 0..4 {
            let hook = hooks[(j + (seed & 3) as usize) % 4];
            let choice = (seed >> (3 * j + 2)) & 7;
            if choice != 0 {
                source.push_str(hook);
            }
            if choice == 1 {
                source.push_str(hook);
            }
            source.push(char::from((seed >> (j * 8)) as u8));
        }
        let (code, text) = match turn(&source, (mode != 0).then_some((script, mode == 2))) {
            Ok(v) => (0, v),
            Err(v) => (5, v),
        };
        let mut status = [9];
        let n = k::web_draw_turn(
            source.as_bytes(),
            script.as_bytes(),
            mode,
            &mut status,
            &mut dst,
        )
        .unwrap();
        assert_eq!(
            (status[0], n),
            (code, text.len() as i64),
            "{source:?}, {script:?}"
        );
        assert_eq!(
            &dst[..n as usize],
            text.as_bytes(),
            "{source:?}, {script:?}"
        );
        counts[usize::from(code != 0)] += 1;
    }
    println!("{} {}", counts[0], counts[1]);
}
