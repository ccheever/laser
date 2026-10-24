// @ref LLP 0002.003#36-benchmark-discipline — compare all arms before timing; padding is never input
use std::{env, fs, path::Path, time::Instant};
use utf8_harness::{Validator, laser, simdutf, std_validate};

const ARMS: [(&str, Validator); 5] = [
    ("a-std", std_validate),
    ("b-simdutf", simdutf::validate),
    ("b-simdutf-errors", simdutf::validate_errors),
    ("c-laser-o3", laser::validate_o3),
    ("c-laser-o0", laser::validate_o0),
];

struct Random(u64);
impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn pick(&mut self, n: usize) -> usize {
        self.next() as usize % n
    }
    fn valid(&mut self, limit: usize) -> Vec<u8> {
        let mut result = Vec::with_capacity(limit);
        while result.len() < limit {
            let range = [0x80, 0x800, 0x10000, 0x110000][self.pick(4)];
            if let Some(ch) = char::from_u32((self.next() % range) as u32) {
                let mut encoded = [0; 4];
                let bytes = ch.encode_utf8(&mut encoded).as_bytes();
                if bytes.len() > limit - result.len() {
                    result.push(b'a');
                } else {
                    result.extend_from_slice(bytes);
                }
            }
        }
        result
    }
}

#[derive(Default)]
struct Suite {
    cases: u64,
    calls: u64,
    disagreements: u64,
}
impl Suite {
    fn check(&mut self, label: &str, input: &[u8], expected: Option<bool>) {
        self.cases += 1;
        let oracle = std::str::from_utf8(input).is_ok();
        if expected.is_some_and(|valid| valid != oracle) {
            self.disagreements += 1;
            eprintln!(
                "fixture disagreement {label} n={} expected={expected:?} std={oracle}",
                input.len()
            );
        }
        let n = input.len();
        let alignment = self.cases as usize % 64;
        let mut storage = vec![0; alignment + n + 64];
        storage[alignment..alignment + n].copy_from_slice(input);
        let mut random = Random(0x4f9e_e4d7_5a93_287b ^ self.cases);
        // [inferred] Vary all padding bytes and source alignment independently of the source contents.
        for padding in 0..3 {
            for byte in &mut storage[alignment + n..] {
                *byte = match padding {
                    0 => 0,
                    1 => 255,
                    _ => random.next() as u8,
                };
            }
            let src = &storage[alignment..];
            for (name, validate) in ARMS {
                self.calls += 1;
                let outcome = validate(src, n);
                if outcome.valid != oracle
                    || outcome.bytes_consumed > n
                    || (outcome.valid && outcome.bytes_consumed != n)
                {
                    self.disagreements += 1;
                    let hex: String = input.iter().map(|b| format!("{b:02x}")).collect();
                    eprintln!(
                        "disagreement case={} label={label} arm={name} n={n} alignment={alignment} padding={padding} expected={oracle} actual={outcome:?} hex={hex}",
                        self.cases
                    );
                }
            }
        }
    }
}

fn main() {
    if let Err(error) = execute() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

fn execute() -> Result<(), String> {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.len() != 2 || args[0] != "--inputs" {
        return Err("usage: differential --inputs bench/raw/generated/inputs.txt".into());
    }
    let started = Instant::now();
    eprintln!("simdutf implementation: {}", simdutf::implementation());
    let mut suite = Suite::default();
    let mut files = Vec::new();
    let mut input_errors = Vec::new();
    for path in fs::read_to_string(&args[1])
        .map_err(|e| e.to_string())?
        .lines()
    {
        match fs::read(path) {
            Ok(bytes) => {
                let expected = Path::new(path)
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("invalid-");
                suite.check(path, &bytes, Some(!expected));
                files.push((path.to_owned(), bytes));
            }
            Err(e) => input_errors.push(format!("{path}: {e}")),
        }
    }
    let input_count = files.len();
    // [inferred] Every byte position at every length 0..200, including all truncation tails.
    let errors: &[&[u8]] = &[
        &[0x80],
        &[0xbf],
        &[0xc0, 0xaf],
        &[0xc1, 0xbf],
        &[0xc2],
        &[0xe0, 0x9f, 0xbf],
        &[0xed, 0xa0, 0x80],
        &[0xe1, 0x80],
        &[0xf0, 0x8f, 0xbf, 0xbf],
        &[0xf4, 0x90, 0x80, 0x80],
        &[0xf1, 0x80, 0x80],
        &[0xf5],
        &[0xff],
        &[0xe1, 0x41, 0x80],
        &[0xf1, 0x80, 0x41, 0x80],
    ];
    for length in 0..=200 {
        suite.check("ascii-length", &vec![b'a'; length], Some(true));
        for offset in 0..length {
            for sequence in errors {
                let mut bytes = vec![b'a'; length];
                let count = sequence.len().min(length - offset);
                bytes[offset..offset + count].copy_from_slice(&sequence[..count]);
                suite.check("error-every-offset", &bytes, Some(false));
            }
        }
    }
    let offset_cases = suite.cases - input_count as u64;
    let mut random = Random(0x43cf_f0a8_19d2_b657);
    for case in 0..250_000 {
        let length = case % 201;
        let mut bytes = if case % 3 == 0 {
            (0..length).map(|_| random.next() as u8).collect()
        } else {
            random.valid(length)
        };
        if case % 3 == 2 && length > 0 {
            for _ in 0..1 + random.pick(4) {
                let offset = random.pick(length);
                bytes[offset] = random.next() as u8;
            }
        }
        suite.check("random-valid-mutated", &bytes, None);
    }
    // [inferred] Mutate every upstream file in full, then many short windows of upstream bytes.
    let dataset: Vec<_> = files
        .iter()
        .filter(|(path, _)| path.contains("/unicode_lipsum/"))
        .collect();
    for (path, original) in &dataset {
        for _ in 0..3 {
            let mut bytes = original.clone();
            if !bytes.is_empty() {
                let offset = random.pick(bytes.len());
                bytes[offset] ^= 0x80;
            }
            suite.check(path, &bytes, None);
        }
    }
    if dataset.is_empty() {
        input_errors.push("no upstream dataset files in input list".into());
    } else {
        for case in 0..20_000 {
            let (_, original) = dataset[random.pick(dataset.len())];
            let start = random.pick(original.len() + 1);
            let length = (case % 201).min(original.len() - start);
            let mut bytes = original[start..start + length].to_vec();
            if !bytes.is_empty() {
                let offset = random.pick(bytes.len());
                bytes[offset] = random.next() as u8;
            }
            suite.check("dataset-window-mutation", &bytes, None);
        }
    }
    for error in &input_errors {
        eprintln!("input error: {error}");
    }
    println!(
        "{{\"inputs\":{input_count},\"offset_cases\":{offset_cases},\"random_cases\":250000,\"dataset_window_mutations\":20000,\"dataset_full_mutations\":{},\"cases\":{},\"validation_calls\":{},\"disagreements\":{},\"input_errors\":{},\"elapsed_seconds\":{:.3}}}",
        dataset.len() * 3,
        suite.cases,
        suite.calls,
        suite.disagreements,
        input_errors.len(),
        started.elapsed().as_secs_f64()
    );
    if suite.disagreements > 0 || !input_errors.is_empty() {
        Err("differential validation failed; all disagreements reported above".into())
    } else {
        Ok(())
    }
}
