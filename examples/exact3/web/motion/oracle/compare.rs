include!(env!("BINDINGS"));
fn main() {
    let mut s = vec![0; 4096];
    let mut b = vec![0; 32768];
    let mut serial = 1;
    for (i, line) in std::fs::read_to_string(std::env::args().nth(1).unwrap())
        .unwrap()
        .lines()
        .enumerate()
    {
        let (meta, words) = line.split_once('|').unwrap();
        let mut h = meta.split(' ');
        let n = h.next().unwrap().parse::<usize>().unwrap();
        let m = h.next().unwrap().parse::<usize>().unwrap();
        let text = h.next().unwrap();
        let t = (0..text.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
            .collect::<Vec<_>>();
        let w = words
            .split_whitespace()
            .map(|x| u64::from_str_radix(x, 16).unwrap())
            .collect::<Vec<_>>();
        let (a, expected) = w.split_at(n);
        let got = wm_call(&mut s, a, &t, &mut b).unwrap_or_else(|e| panic!("row {} {e:?}", i + 1))
            as usize;
        if a[0] == 0 {
            s[1] = serial
        }
        serial = s[1];
        if &b[..got] != expected {
            let j = b
                .iter()
                .zip(expected)
                .position(|(x, y)| x != y)
                .unwrap_or(got.min(m));
            let (x, y) = (b[j], expected.get(j).copied().unwrap_or_default());
            panic!(
                "row {} op {} got len {got} expected {m} word {j} got {x:x} {} expected {y:x} {}",
                i + 1,
                a[0],
                f64::from_bits(x),
                f64::from_bits(y)
            )
        }
    }
}
