// Marshal long loans without constructing one contiguous ABI input. All
// membership, ordering, qualification and diagnostic decisions stay in K.
use super::*;
use packing::{class, put};

const WINDOW: usize = 1 << 20;
pub const LIMIT: usize = 64 * WINDOW;

pub fn large<'a>(mut fields: impl Iterator<Item = &'a str>) -> bool {
    fields
        .try_fold(LIMIT, |budget, s| budget.checked_sub(s.len() + 16))
        .is_none()
}

fn compare(a: &str, b: &str) -> i32 {
    let (mut a, mut b) = (a.as_bytes(), b.as_bytes());
    loop {
        let (x, y) = (a.len().min(WINDOW), b.len().min(WINDOW));
        let cmp = k::rc_page_compare(&a[..x], &b[..y]).unwrap();
        if cmp != 0 || (x == a.len() && y == b.len()) {
            return cmp;
        }
        a = &a[x..];
        b = &b[y..];
    }
}

fn insert<'a>(loans: &mut Vec<&'a str>, key: &'a str) -> bool {
    let mut bounds = [0, loans.len() as u64];
    let mut order = 2;
    loop {
        match k::rc_page_step(&mut bounds, order).unwrap() {
            0 => return false,
            n if n > 0 => {
                loans.insert((n - 1) as usize, key);
                return true;
            }
            n => order = compare(key, loans[(-1 - n) as usize]),
        }
    }
}

pub fn scan(symbols: &[&str], assets: &[&str]) -> Result<(), Vec<ReleaseLeak>> {
    let mut out = vec![];
    for (asset, items) in [(false, symbols), (true, assets)] {
        let mut loans = vec![];
        for &item in items {
            let mut mask = 0;
            let mut tail = item.as_bytes();
            loop {
                mask = k::rc_page_mask(mask, &tail[..tail.len().min(WINDOW)], asset).unwrap();
                if tail.len() <= WINDOW {
                    break;
                }
                tail = &tail[WINDOW - 19..];
            }
            if mask == 0 || !insert(&mut loans, item) {
                continue;
            }
            let mut buf = [0; 512];
            let n = k::rc_page_text(mask, &mut buf).unwrap();
            let text = [std::str::from_utf8(&buf[..usize::try_from(n).unwrap()]).unwrap()];
            let leaks = if asset {
                scan_release_artifacts(&[], &text)
            } else {
                scan_release_artifacts(&text, &[])
            };
            for mut leak in leaks.unwrap_err() {
                leak.item = item.to_owned();
                out.push(leak)
            }
        }
    }
    if out.is_empty() {
        Ok(())
    } else {
        Err(out)
    }
}

// Any longer digest stays strictly longer than 64 bytes. Preserve its
// leading bytes, including the UTF-8 boundary at byte 12. Full equality
// for the receipt key is established separately before this projection.
pub fn prefix(s: &str) -> &str {
    &s[..s.floor_char_boundary(512)]
}

pub fn pin(p: &ExternalPackagePin, actual: &str) -> Result<(), String> {
    let mut input = vec![];
    let loan = "\0".repeat(65);
    put(
        &mut input,
        &[
            "",
            prefix(&p.pinned_sha256),
            if actual.len() > 64 { &loan } else { actual },
        ],
    );
    let bytes = run(0, input);
    if bytes.is_empty() {
        return Ok(());
    }
    let body = std::str::from_utf8(&bytes).unwrap();
    let mut result = p.package_id.clone();
    if let Some((left, right)) = body.split_once(&loan) {
        result.push_str(left);
        result.push_str(actual);
        result.push_str(right);
    } else {
        result.push_str(body)
    }
    Err(result)
}

pub fn need_pages(
    t: &HostSupportTable,
    e: &HourlyModuleEvidence,
    cells: &[RequiredSliceCell],
    shipped: Option<&[&str]>,
) -> bool {
    let mut remaining = LIMIT.saturating_sub(e.record_sha256.len());
    macro_rules! debit {
        ($n:expr) => {
            if let Some(n) = remaining.checked_sub($n) {
                remaining = n
            } else {
                return true;
            }
        };
    }
    if let Some(shipped) = shipped {
        for s in shipped {
            debit!(s.len() + 16);
        }
    }
    let mut longest = 0;
    for r in &t.rows {
        let reason = match &r.status {
            DeclaredSupportStatus::DeclaredRefusal { reason } => reason.len(),
            _ => 0,
        };
        longest = longest.max(reason);
        debit!(
            256 + r.package_id.len()
                + r.provider.len()
                + r.slice.len()
                + r.target_schema_digest.len()
                + reason
        );
    }
    for r in e.unattended_receipts.iter().chain(&e.verified_attestations) {
        let k = &r.key;
        debit!(
            256 + r.package_id.len()
                + k.provider.len()
                + k.capability_slice.len()
                + k.target_schema_digest.len()
                + k.target_impl_digest.len()
        );
    }
    for c in cells {
        debit!(
            512 + c.package_id.len()
                + c.provider.len()
                + c.slice.len()
                + c.expected_impl_digest.len()
                + longest
        );
    }
    remaining == 0
}

pub fn roster(
    shipped: &[&str],
    t: &HostSupportTable,
    e: &HourlyModuleEvidence,
) -> BetaRosterVerdict {
    let mut slots: [Vec<u8>; 169] = std::array::from_fn(|_| vec![]);
    let mut extras = vec![];
    for &p in shipped {
        match k::rc_page_slot(0, prefix(p).as_bytes(), b"", false).unwrap() {
            -2 => {
                insert(&mut extras, p);
            }
            n => {
                let v = &mut slots[n as usize];
                v.clear();
                put(v, &["P", p])
            }
        }
    }
    for r in &t.rows {
        let flag = matches!(r.status, DeclaredSupportStatus::Supported { .. });
        let target = r.target.as_str();
        let n =
            k::rc_page_slot(1, prefix(&r.package_id).as_bytes(), target.as_bytes(), flag).unwrap();
        if n >= 0 {
            let v = &mut slots[n as usize];
            v.clear();
            put(
                v,
                &["S", &r.package_id, target, if flag { "1" } else { "0" }],
            );
        }
    }
    for r in e.unattended_receipts.iter().chain(&e.verified_attestations) {
        let target = r.key.target.as_str();
        let n = k::rc_page_slot(
            2,
            prefix(&r.package_id).as_bytes(),
            target.as_bytes(),
            r.satisfies_bar(),
        )
        .unwrap();
        if n >= 0 {
            let v = &mut slots[n as usize];
            v.clear();
            put(v, &["R", &r.package_id, target]);
            packing::bar_page(v, r);
        }
    }
    let mut input = vec![];
    put(
        &mut input,
        &[if e.single_signer_verified { "1" } else { "0" }],
    );
    if !extras.is_empty() {
        put(&mut input, &["P", ""])
    }
    for row in slots {
        input.extend(row)
    }
    let mut verdict = beta_roster::decode(&run(5, input));
    verdict.unwaived_extra_packages = extras.into_iter().map(str::to_owned).collect();
    verdict
}

// Templates contain fixed labels, four single-byte loan IDs and at most
// twelve bytes from each digest. A sixteen-NUL escape cannot occur in any
// digest prefix. Insertions are never parsed a second time.
const ESC: &str = "\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0";
fn expand(mut text: &str, loans: [&str; 4]) -> String {
    let mut out = String::new();
    while let Some((literal, tail)) = text.split_once(ESC) {
        out.push_str(literal);
        out.push_str(loans[(tail.as_bytes()[0] - b'0') as usize]);
        text = &tail[1..];
    }
    out.push_str(text);
    out
}

pub fn promote(
    t: &HostSupportTable,
    cells: &[RequiredSliceCell],
    e: &HourlyModuleEvidence,
) -> PromotionVerdict {
    let mut header = vec![];
    put(
        &mut header,
        &[
            if e.single_signer_verified { "1" } else { "0" },
            prefix(&e.record_sha256),
        ],
    );
    let mut result = decode_promotion(&run(2, header), str::to_owned);
    let ids: [String; 4] = std::array::from_fn(|i| format!("{ESC}{i}"));
    for c in cells {
        let mut input = vec![];
        // Only the header page checks the caller's record.
        put(&mut input, &["1", &"0".repeat(64)]);
        let mut reason = "";
        let key = |p: &str, v: &str, s: &str, target: Target| {
            [
                compare(&c.package_id, p),
                compare(&c.provider, v),
                compare(&c.slice, s),
                compare(c.target.as_str(), target.as_str()),
            ]
        };
        for row in &t.rows {
            let order = key(&row.package_id, &row.provider, &row.slice, row.target);
            if !k::rc_page_match(&order, b"", b"", b"").unwrap() {
                continue;
            }
            let flag = match &row.status {
                DeclaredSupportStatus::DeclaredRefusal { reason: msg } => {
                    reason = msg;
                    "0"
                }
                _ => "1",
            };
            let class_name = class(row.receipt_class);
            put(
                &mut input,
                &[
                    "S",
                    &ids[0],
                    &ids[1],
                    &ids[2],
                    row.target.as_str(),
                    class_name,
                    prefix(&row.target_schema_digest),
                    flag,
                    &ids[3],
                ],
            );
            'pools: for (pool, receipts) in [
                ("U", &e.unattended_receipts),
                ("A", &e.verified_attestations),
            ] {
                for r in receipts {
                    let q = &r.key;
                    let [a, b, d, f] =
                        key(&r.package_id, &q.provider, &q.capability_slice, q.target);
                    let order = [
                        a,
                        b,
                        d,
                        f,
                        compare(&q.target_schema_digest, &row.target_schema_digest),
                        compare(&q.target_impl_digest, &c.expected_impl_digest),
                    ];
                    if k::rc_page_match(
                        &order,
                        class_name.as_bytes(),
                        class(q.receipt_class).as_bytes(),
                        pool.as_bytes(),
                    )
                    .unwrap()
                    {
                        put(
                            &mut input,
                            &[
                                "R",
                                &ids[0],
                                &ids[1],
                                &ids[2],
                                q.target.as_str(),
                                class(q.receipt_class),
                                pool,
                            ],
                        );
                        packing::bar_page(&mut input, r);
                        break 'pools;
                    }
                }
            }
            break;
        }
        put(
            &mut input,
            &[
                "C",
                &ids[0],
                &ids[1],
                &ids[2],
                c.target.as_str(),
                prefix(&c.expected_impl_digest),
            ],
        );
        let page = decode_promotion(&run(2, input), |s| {
            expand(s, [&c.package_id, &c.provider, &c.slice, reason])
        });
        result.admit_head_advance &= page.admit_head_advance;
        result.failures.extend(page.failures);
        result.statuses.extend(page.statuses);
    }
    result
}
