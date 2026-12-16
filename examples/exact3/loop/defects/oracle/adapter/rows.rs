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
    if bypass("shape") {
        return vec![];
    }
    let (words, text) = pack(&table.defect);
    let mut ends = vec![0; 1 + table.defect.len() * 3];
    let answer = written(|dst| ffi::lo_defects_shape(&words, &text, &mut ends, dst).unwrap());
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

fn witness(bytes: &[u8], prefix: &str, expect: &str) -> Option<String> {
    if bypass("witness") {
        return None;
    }
    let span = ffi::lo_defects_witness(bytes, prefix.as_bytes(), expect.as_bytes()).unwrap();
    (span != u64::MAX).then(|| view(bytes, span).to_owned())
}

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

fn classify_run(
    phase: &str,
    unit: &Unit,
    output: Result<Output, String>,
    mut check_bytes: Option<Vec<u8>>,
    interrupted: bool,
) -> UnitRun {
    if bypass("classify") {
        return UnitRun::default();
    }
    let (flags, code, log) = match &output {
        Err(s) => (1, None, s.as_str()),
        Ok(o) => (
            2 * u32::from(o.timed_out) + 4 * u32::from(o.success),
            o.code,
            o.log.as_str(),
        ),
    };
    let flags = flags
        + 8 * u32::from(interrupted)
        + 16 * u32::from(code.is_some())
        + 32 * u32::from(unit.unavailable_exit.is_some())
        + 64 * u32::from(check_bytes.is_some());
    let mut bits = 0;
    let mut size = [0];
    let msg = written(|dst| {
        bits = ffi::lo_defects_classify(
            phase.as_bytes(),
            log.as_bytes(),
            flags,
            code.unwrap_or_default(),
            unit.unavailable_exit.unwrap_or_default(),
            &mut size,
            dst,
        )
        .unwrap();
        size[0]
    });
    if bits & 8 == 0 {
        check_bytes = None;
    }
    UnitRun {
        exit: code.filter(|_| bits & 16 != 0),
        digest: check_bytes.as_deref().map(lo_digest),
        check_bytes,
        failure: (bits & 1 != 0).then_some(msg),
        unavailable: unit.unavailable_exit.filter(|_| bits & 4 != 0),
        interrupted: bits & 2 != 0,
    }
}
