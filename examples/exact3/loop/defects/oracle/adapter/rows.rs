include!(env!("LO_DEFECTS_ABI"));

fn bypass(entry: &str) -> bool {
    std::env::var("LO_DEFECTS_BYPASS").as_deref() == Ok(entry)
}

fn written(mut f: impl FnMut(&mut [u8]) -> u64) -> String {
    let mut dst = vec![0; 128];
    loop {
        let need = u32::try_from(f(&mut dst)).unwrap() as usize;
        if need <= dst.len() {
            dst.truncate(need);
            return String::from_utf8(dst).unwrap();
        }
        dst.resize(need, 0);
    }
}
fn literal(code: u32) -> String {
    if bypass("literal") {
        return String::new();
    }
    written(|dst| ffi::lo_defects_literal(code, dst).unwrap())
}
fn put(text: &mut Vec<u8>, s: &str) -> u64 {
    let start = text.len() as u64;
    text.extend_from_slice(s.as_bytes());
    start << 32 | s.len() as u64
}
fn view(text: &[u8], span: u64) -> &str {
    let start = (span >> 32) as usize;
    std::str::from_utf8(&text[start..start + span as u32 as usize]).unwrap()
}
fn pack(rows: &[Defect]) -> (Vec<u64>, Vec<u8>) {
    let mut words = vec![];
    let mut text = vec![];
    for d in rows {
        for field in [&d.id, &d.class, &d.platform, &d.unit, &d.seed, &d.expect] {
            words.push(put(&mut text, field));
        }
        words.push(d.awaited.as_ref().map_or(u64::MAX, |s| put(&mut text, s)));
    }
    (words, text)
}

impl Defect {
    pub fn active(&self) -> bool {
        if bypass("active") {
            return false;
        }
        ffi::lo_defects_active(self.awaited.as_ref().map_or(u32::MAX, |_| 0)).unwrap()
    }
    pub fn witness_prefix(&self) -> String {
        if bypass("prefix") {
            return String::new();
        }
        written(|dst| ffi::lo_defects_prefix(self.seed.as_bytes(), dst).unwrap())
    }
    pub fn misshapen(&self) -> Option<&'static str> {
        if bypass("misshapen") {
            return Some("invalid");
        }
        let option = self.awaited.as_deref();
        let code = ffi::lo_defects_misshapen(
            self.unit.as_bytes(),
            self.seed.as_bytes(),
            self.expect.as_bytes(),
            option.map_or(u32::MAX, |_| 0),
            option.unwrap_or("").as_bytes(),
        )
        .unwrap();
        static ACTIVE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
        static AWAITED: std::sync::OnceLock<String> = std::sync::OnceLock::new();
        match code {
            0 => None,
            1 => Some(ACTIVE.get_or_init(|| literal(code))),
            2 => Some(AWAITED.get_or_init(|| literal(code))),
            _ => unreachable!(),
        }
    }
}

pub fn shape(table: &Table) -> Vec<String> {
    let (words, text) = pack(&table.defect);
    projected_shape(&words, &text)
}
fn projected_shape(words: &[u64], text: &[u8]) -> Vec<String> {
    if bypass("shape") {
        return vec![];
    }
    let mut ends = vec![0; 1 + words.len() / 7 * 3];
    let answer = written(|dst| ffi::lo_defects_shape(words, text, &mut ends, dst).unwrap());
    let mut start = 0;
    ends[1..1 + ends[0] as usize]
        .iter()
        .map(|&end| {
            let s = answer[start..end as usize].to_owned();
            start = end as usize;
            s
        })
        .collect()
}

#[cfg(test)]
fn judge(row: &Defect, run: &UnitRun) -> (&'static str, Option<String>) {
    if bypass("judge") {
        return ("", None);
    }
    let mut info = [0; 2];
    let mut tag = 0;
    let flags = u32::from(run.failure.is_some())
        + 2 * u32::from(run.interrupted)
        + 4 * u32::from(run.unavailable.is_some())
        + 8 * u32::from(run.check_bytes.is_some());
    let prefix = row.witness_prefix();
    let msg = written(|dst| {
        tag = ffi::lo_defects_judge(
            row.seed.as_bytes(),
            row.expect.as_bytes(),
            prefix.as_bytes(),
            run.check_bytes.as_deref().unwrap_or_default(),
            run.failure.as_deref().unwrap_or("").as_bytes(),
            flags,
            &mut info,
            dst,
        )
        .unwrap();
        info[1]
    });
    let status = match tag {
        4 => QUALIFIED,
        5 => "refused",
        6 => "interrupted",
        7 => "unavailable",
        _ => unreachable!(),
    };
    (status, (tag != 4).then_some(msg))
}

#[cfg(test)]
fn classify_run(
    phase: &str,
    unit: &Unit,
    output: Result<Output, String>,
    check_bytes: Option<Vec<u8>>,
    interrupted: bool,
) -> UnitRun {
    let mut loan = Loan::default();
    let phase = match phase {
        "requirements" => 0,
        "build preparation" => 1,
        "preparation" => 2,
        "check" => 3,
        _ => unreachable!(),
    };
    project_output(
        &mut loan,
        phase,
        unit,
        output,
        check_bytes,
        interrupted,
        None,
    );
    let [flags, exit, unavailable, n, _] = loan.words;
    UnitRun {
        exit: (exit != u64::MAX).then_some(exit as i32),
        digest: (flags & 8 != 0)
            .then(|| String::from_utf8(loan.payload[n as usize..].to_vec()).unwrap()),
        check_bytes: (flags & 8 != 0).then_some(loan.check),
        failure: (flags & 1 != 0)
            .then(|| String::from_utf8(loan.payload[..n as usize].to_vec()).unwrap()),
        unavailable: (unavailable != u64::MAX).then_some(unavailable as i32),
        interrupted: flags & 2 != 0,
    }
}
