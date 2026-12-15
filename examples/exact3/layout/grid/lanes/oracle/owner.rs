mod waterfall;
use waterfall::host::Session;
fn main() {
    let mut session = Session::new(2).unwrap();
    let mut count = 0;
    for line in include_str!("phases.tsv").lines() {
        let i = count % 2;
        session.create(i).unwrap();
        let bytes: Vec<_> = (0..line.len())
            .step_by(2)
            .map(|n| u8::from_str_radix(&line[n..n + 2], 16).unwrap())
            .collect();
        let words: Vec<_> = bytes
            .chunks_exact(8)
            .map(|b| u64::from_le_bytes(b.try_into().unwrap()))
            .collect();
        let mut p = 0;
        let mut out = [0; 196];
        while p < words.len() {
            let [op, n, expect, answer] = <[u64; 4]>::try_from(&words[p..p + 4]).unwrap();
            let end = p + 4 + n as usize;
            let action = session
                .drive(i, op as u32, &words[p + 4..end], &mut out)
                .unwrap();
            assert_eq!(u64::from(action), expect, "trace {count} word {p}");
            assert_eq!(
                &out[..answer as usize],
                &words[end..end + answer as usize],
                "trace {count} word {p}"
            );
            if matches!(action & 255, 13 | 14) {
                // Once refused, the slot cannot be resumed until destruction.
                assert_eq!(session.drive(i, 0, &[], &mut out).unwrap(), 14);
            }
            p = end + answer as usize;
        }
        session.destroy(i).unwrap();
        assert!(session.drive(i, 0, &[], &mut out).is_err());
        count += 1;
    }
    println!("{count}");
}
