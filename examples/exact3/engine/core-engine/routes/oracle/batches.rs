// The check extracts the unchanged pending.retain block from dialogs.rs.
mod k {
    include!("abi/routes.rs");
}

#[derive(Clone, Copy, PartialEq)]
enum DialogAction {
    ShowModal = 3,
    Close = 4,
}
struct Command {
    target: u32,
    action: DialogAction,
}
struct Dialogs {
    pending: Vec<Command>,
    presented: Vec<u32>,
}

fn retain(dialogs: &mut Dialogs) {
    // RETAIN
}

fn next(x: &mut u64) -> u64 {
    *x ^= *x << 13;
    *x ^= *x >> 7;
    *x ^= *x << 17;
    *x
}

fn main() {
    let mut x = 1209;
    let mut kept = 0;
    let mut total = 0;
    let mut recognized = 0;
    let mut words = [0; 20];
    let mut output = [0; 20];
    let mut resolved = [0; 20];
    let mut dialogs = Dialogs {
        pending: Vec::new(),
        presented: Vec::new(),
    };
    for i in 0..1_000_000 {
        let seed = next(&mut x);
        let mut bytes = seed.to_le_bytes();
        bytes[0] = i as u8;
        let random = String::from_utf8_lossy(&bytes);
        let s = match i % 10 {
            0 => "showModal",
            1 => "close",
            2 => "close\0",
            3 => "showModal ",
            4 => "\n山é",
            5 => "",
            _ => &random,
        };
        let action = match s {
            "showModal" => 3,
            "close" => 4,
            _ => 0,
        };
        assert_eq!(
            k::ce_routes_command(s.as_bytes()).unwrap(),
            action,
            "{i} {s:?}"
        );
        recognized += u32::from(action != 0);

        let mut ends = [0; 2];
        let mut names = [0; 48];
        let mut count = 0;
        for text in ["close", s, s] {
            let handle =
                k::ce_routes_intern(text.as_bytes(), count, &mut ends, &mut names).unwrap();
            assert_eq!(handle, if text == "close" { 1 } else { 2 }, "{i} {s:?}");
            count = count.max(handle);
        }
        let mut diagnostic = [0; 160];
        let n = k::ce_routes_refusal(
            s.as_bytes(),
            random.as_bytes(),
            s.as_bytes(),
            &mut diagnostic,
        )
        .unwrap();
        let wanted =
            format!("the location table refuses \u{60}{s}\u{60} (route \u{60}{random}\u{60}): {s}");
        assert_eq!(&diagnostic[..n as usize], wanted.as_bytes(), "{i} {s:?}");

        dialogs.pending.clear();
        dialogs.presented.clear();
        for j in 0..8 {
            if (seed >> j) & 1 != 0 {
                dialogs.presented.push(j);
            }
        }
        let n = (next(&mut x) % 21) as usize;
        let prior = (next(&mut x) % (n + 1) as u64) as usize;
        for j in 0..n {
            let v = next(&mut x);
            let target = (v & 7) as u32;
            let action = if v & 8 == 0 {
                DialogAction::Close
            } else {
                DialogAction::ShowModal
            };
            words[j] = ((action as u64) << 32) | target as u64;
            resolved[j] = u32::from(j < prior || v & 0x30 != 0);
            if resolved[j] != 0 {
                dialogs.pending.push(Command { target, action });
            }
        }
        output[..prior].copy_from_slice(&words[..prior]);
        let got = k::ce_routes_resolve(
            &dialogs.presented,
            &words[prior..n],
            &resolved[prior..n],
            prior as u32,
            &mut output[..n],
        )
        .unwrap();
        retain(&mut dialogs);
        let want = dialogs
            .pending
            .iter()
            .map(|cmd| ((cmd.action as u64) << 32) | cmd.target as u64);
        assert!(
            want.eq(output[..got as usize].iter().copied()),
            "case {i} seed {seed} prior {prior} {:?} {:?} {:?}",
            dialogs.presented,
            &words[..n],
            &resolved[..n]
        );
        kept += got;
        total += 1;
    }
    let (changes, whole) = deltas();
    println!("{total} {recognized} {kept} {changes} {whole}");
}
