use crate::bridge::library as k;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RedactReport {
    pub redacted: String,
    pub secret_matches: usize,
    pub high_entropy_hits: usize,
}

pub fn redact_text(input: &str) -> RedactReport {
    let mut stats = [0; 2];
    let mut cap = input.len().max(32);
    loop {
        let (mut tmp, mut dst) = (vec![0; cap], vec![0; cap]);
        let n = k::xcli_redact(input.as_bytes(), &mut tmp, &mut dst, &mut stats).unwrap();
        if n == -1 {
            cap = cap.checked_mul(2).unwrap();
            continue;
        }
        dst.truncate(n.try_into().unwrap());
        return RedactReport {
            redacted: String::from_utf8(dst).unwrap(),
            secret_matches: stats[0] as usize,
            high_entropy_hits: stats[1] as usize,
        };
    }
}

pub fn sanitize_repro_url(raw: &str) -> Option<String> {
    let mut dst = vec![0; raw.len()];
    let n = k::xcli_repro_url(raw.as_bytes(), &mut dst).unwrap();
    dst.truncate(n.try_into().unwrap());
    (n != 0).then(|| String::from_utf8(dst).unwrap())
}
