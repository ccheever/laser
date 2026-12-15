// The generated draw corpus has one setup frame and a small command alphabet.
// Preserve each exact ordered request and response. Only the transport changes.
use exact_gpu_device::*;
use std::io::Write;
fn u(b: &[u8], i: usize) -> usize {
    u32::from_le_bytes(b[i..i + 4].try_into().unwrap()) as usize
}
fn main() {
    let s = std::env::var("S").unwrap();
    let b = std::fs::read(format!("{s}/vectors")).unwrap();
    let mut names = std::collections::BTreeSet::new();
    for line in std::fs::read_to_string(format!("{s}/cases.tsv"))
        .unwrap()
        .lines()
    {
        if line.starts_with(
            "validate::kept::generated_frames_are_answered_as_the_whole_check_answers_them\t3\t",
        ) {
            names.insert(line.split('\t').last().unwrap().parse::<usize>().unwrap());
        }
    }
    let mut p = 0;
    let mut i = 0;
    let mut setup = vec![];
    let mut dict = Frame {
        commands: vec![],
        bytes: vec![],
    };
    let mut count = 0;
    let mut rows = std::fs::File::create(format!("{s}/rows")).unwrap();
    while p < b.len() {
        let q = p + 12 + u(&b, p + 4);
        let end = q + u(&b, p + 8);
        if names.contains(&i) && u(&b, p + 12 + 28) == 1 {
            let src = &b[p + 12..q];
            assert_eq!(u(src, 24), 0);
            assert_eq!(u(src, 28), 1);
            let at = 36 + u(src, 32);
            let mut prefix = src[..at].to_vec();
            prefix.extend(&b[q..q + 20]);
            if setup.is_empty() {
                setup = prefix.clone();
            }
            assert_eq!(prefix, setup);
            let f = decode(&src[at + 4..]).unwrap();
            assert!(f.bytes.is_empty());
            let mut ids = vec![u8::try_from(f.commands.len()).unwrap()];
            for c in f.commands {
                let j = dict
                    .commands
                    .iter()
                    .position(|v| *v == c)
                    .unwrap_or_else(|| {
                        dict.commands.push(c.clone());
                        dict.commands.len() - 1
                    });
                assert_eq!(dict.commands[j], c);
                ids.push(u8::try_from(j).unwrap());
            }
            let answer = &b[q + 20..end];
            ids.push(u8::try_from(answer.len()).unwrap());
            ids.extend(answer);
            count += 1;
            rows.write_all(&(i as u32).to_le_bytes()).unwrap();
            rows.write_all(&ids).unwrap();
        }
        p = end;
        i += 1;
    }
    println!(
        "{} generated inputs, {} distinct commands",
        count,
        dict.commands.len()
    );
    std::fs::write(format!("{s}/scene"), setup).unwrap();
    std::fs::write(format!("{s}/dictionary"), encode(&dict)).unwrap();
}
