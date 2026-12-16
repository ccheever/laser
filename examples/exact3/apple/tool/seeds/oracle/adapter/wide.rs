use super::{at_seed_wide_apply, at_seed_wide_text, names, SeedRegistry, SeedSelection};

pub const PAGE: usize = 65536;

fn window(data: &[u8], start: usize, page: usize) -> &[u8] {
    &data[start..(start + page).min(data.len())]
}

pub fn valid(data: &[u8], page: usize) -> bool {
    let mut i = 0;
    while i < data.len() {
        let a = window(data, i, page);
        let n = at_seed_wide_text(a, i + a.len() < data.len()).unwrap();
        if n < 0 {
            return false;
        }
        assert!(n > 0);
        i += n as usize;
    }
    true
}

// Paged transfer. Predicate replies come exclusively from K's name query.
// The only edits here are buffer movement and append requests issued by K.
pub fn apply(
    reg: &SeedRegistry,
    file: &str,
    source: &[u8],
    choice: SeedSelection<'_>,
    page: usize,
) -> Result<String, String> {
    let (seed, only) = match choice {
        SeedSelection::Only(s) => (s, true),
        SeedSelection::All => ("", false),
    };
    let mut data = source.to_owned();
    let mut job = [0u64; 9];
    let mut message = Vec::new();
    let mut scratch = vec![0; 128 + page * 10];
    loop {
        let op = job[0];
        let row = reg.patches.get(job[1] as usize);
        let mut matched = false;
        let mut more = false;
        let mut a: &[u8] = &[];
        let mut b: &[u8] = &[];
        let cur = job[6] as usize;
        match op {
            0 | 8 | 9 => {}
            1 => {
                matched = names::paged(
                    Some(seed),
                    reg.retired_seeds.len(),
                    |i| &reg.retired_seeds[i],
                    page,
                )
                .0
            }
            2 => matched = names::paged(Some(file), 1, |_| &row.unwrap().file, page).0,
            3 => {
                let seeds = &row.unwrap().seeds;
                matched = names::paged(Some(seed), seeds.len(), |i| &seeds[i], page).0;
            }
            4 => {
                let find = row.unwrap().find.as_bytes();
                let loan = if page == PAGE { find.len().clamp(page, 1 << 30) } else { page };
                a = window(&data, job[2] as usize + cur, 2 * loan);
                b = window(find, cur, loan);
            }
            5 => {
                let patch = row.unwrap();
                let start = job[4] as usize;
                let from = job[2] as usize;
                let to = job[6] as usize;
                let n = data.len();
                let new_n = job[3] as usize;
                data.resize(n.max(new_n), 0);
                data.copy_within(from..n, to);
                data[start..to].copy_from_slice(patch.replace.as_bytes());
                data.truncate(new_n);
            }
            7 => message.extend(file.as_bytes()),
            6 | 10 => {
                let s = if op == 6 {
                    seed
                } else {
                    &row.unwrap().seeds[job[5] as usize]
                };
                let end = s.floor_char_boundary((cur + page).min(s.len()));
                a = &s.as_bytes()[cur..end];
                more = end < s.len();
            }
            _ => unreachable!(),
        }
        let status = at_seed_wide_apply(
            only,
            matched,
            row.is_some_and(|p| p.infrastructure),
            more,
            reg.patches.len() as u64,
            row.map_or(0, |p| p.seeds.len() as u64),
            data.len() as u64,
            row.map_or(0, |p| p.find.len() as u64),
            row.map_or(0, |p| p.replace.len() as u64),
            a,
            b,
            &mut job,
            &mut scratch,
        )
        .unwrap();
        let start = job[7] as usize;
        message.extend(&scratch[start..start + job[8] as usize]);
        match status {
            0 => return Ok(String::from_utf8(data).unwrap()),
            -2 => return Err(String::from_utf8(message).unwrap()),
            _ => assert!(status > 0 && status as u64 == job[0]),
        }
    }
}
