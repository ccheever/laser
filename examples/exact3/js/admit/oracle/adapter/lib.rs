// Only the public data declarations come from the reference.
include!("types.rs");
mod k {
    include!(concat!(env!("TMPDIR"), "/full/admit.rs"));
}
include!("reasons.rs");

impl AdmissionReport {
    pub fn passed(&self) -> bool {
        k::ja_passed(
            self.findings.len().try_into().unwrap(),
            self.admitted_traps.len().try_into().unwrap(),
        )
        .unwrap()
    }
    pub fn passed_after_trap_rewrite(&self) -> bool {
        k::ja_passed_after_trap_rewrite(self.findings.len().try_into().unwrap()).unwrap()
    }
}
fn word(data: &[u8], i: usize) -> usize {
    u32::from_le_bytes(data[i..i + 4].try_into().unwrap()) as usize
}
fn call(
    src: &str,
    origin: ModuleOrigin,
    g: GrantedCapabilities,
    rewrite: bool,
) -> (AdmissionReport, Option<String>) {
    let n = src.len();
    assert!(
        n < u32::MAX as usize,
        "input exceeds the portable source domain"
    );
    let mut tokens = vec![0; 18 * n.min(4096) + 36];
    let mut cooked = vec![0; n];
    let mut dst = vec![0; 1024 + n.min(4096) * 2];
    let grants = g.clock as u32 + 2 * g.timers as u32 + 4 * g.crypto_random as u32;
    // K owns the continuation. Preserve it and all buffer prefixes on growth.
    let mut state = [0; 24];
    let used = loop {
        let len = k::ja_resume(
            src.as_bytes(),
            origin as u32,
            grants,
            rewrite,
            &mut tokens,
            &mut cooked,
            &mut dst,
            &mut state,
        )
        .unwrap();
        if len == 3 {
            let cap = (tokens.len() * 2).min(u32::MAX as usize);
            assert!(
                cap > tokens.len(),
                "token storage exceeds the portable slice domain"
            );
            tokens.resize(cap, 0);
            continue;
        }
        if len != 4 {
            assert!(len >= 28);
            break len as usize;
        }
        let mut cap = dst.len() * 2;
        if rewrite {
            cap = cap.max(n + 28);
        }
        let cap = cap.min(u32::MAX as usize - 1);
        assert!(cap > dst.len(), "report exceeds portable output capacity");
        dst.resize(cap, 0);
    };
    let end = word(&dst, 24);
    let mut r = AdmissionReport {
        findings: Vec::with_capacity(word(&dst, 0)),
        admitted_traps: Vec::with_capacity(word(&dst, 4)),
        bridged_e14: Vec::with_capacity(word(&dst, 8)),
        guarded_probes: Vec::with_capacity(word(&dst, 12)),
    };
    let mut p = 28;
    while p < end {
        let (disposition, list) = match word(&dst, p) {
            0 => (Disposition::AdmittedGuardedProbe, &mut r.guarded_probes),
            1 => (Disposition::AdmittedBridgedE14, &mut r.bridged_e14),
            2 => (Disposition::AdmittedLazyTrap, &mut r.admitted_traps),
            3 => (Disposition::Refused, &mut r.findings),
            _ => panic!("invalid disposition"),
        };
        let mid = p + 28 + word(&dst, p + 20);
        let next = mid + word(&dst, p + 24);
        let flags = word(&dst, p + 16);
        let reason = std::str::from_utf8(&dst[mid..next]).unwrap();
        list.push(Finding {
            symbol: std::str::from_utf8(&dst[p + 28..mid]).unwrap().to_owned(),
            line: word(&dst, p + 4),
            byte_start: word(&dst, p + 8),
            byte_end: word(&dst, p + 12),
            in_function: flags & 1 != 0,
            shorthand_key: flags & 2 != 0,
            disposition,
            reason: REASONS.iter().copied().find(|&s| s == reason).unwrap(),
        });
        p = next;
    }
    assert_eq!(p, end);
    let text = (rewrite && word(&dst, 20) == 1)
        .then(|| std::str::from_utf8(&dst[end..used]).unwrap().to_owned());
    (r, text)
}
pub fn admit_source(
    src: &str,
    origin: ModuleOrigin,
    grants: GrantedCapabilities,
) -> AdmissionReport {
    call(src, origin, grants, false).0
}
pub fn admit_and_rewrite_traps(
    src: &str,
    origin: ModuleOrigin,
    grants: GrantedCapabilities,
) -> Result<(String, AdmissionReport), AdmissionReport> {
    let (r, text) = call(src, origin, grants, true);
    match text {
        Some(s) => Ok((s, r)),
        None => Err(r),
    }
}
