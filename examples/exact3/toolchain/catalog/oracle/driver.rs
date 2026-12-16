use crate::catalog::VerifiedCatalog;
use crate::cohort::CatalogReleaseStatus;
use crate::release::ReleaseHead;
use crate::{refuse, xtc, Result};

pub(crate) fn statuses(heads: &[ReleaseHead]) -> Vec<CatalogReleaseStatus> {
    let mut bytes = Vec::new();
    let mut offsets = vec![0];
    for h in heads {
        bytes.extend_from_slice(h.commit.as_bytes());
        offsets.push(bytes.len().try_into().unwrap());
    }
    let mut v = vec![9; heads.len()];
    assert!(xtc::xtc_catalog_step(&bytes, &offsets, &mut v).unwrap());
    v.into_iter()
        .map(|x| match x {
            0 => CatalogReleaseStatus::Active,
            1 => CatalogReleaseStatus::Withdrawn,
            _ => unreachable!(),
        })
        .collect()
}
pub(crate) fn validity(issued: u64, expires: u64, window: u64, now: Option<u64>) -> Result<()> {
    let mut buf = [0; 128];
    let n = xtc::xtc_catalog_validity(
        issued,
        expires,
        window,
        now.is_some(),
        now.unwrap_or_default(),
        &mut buf,
    )
    .unwrap();
    if n == 0 {
        Ok(())
    } else {
        Err(refuse(
            "toolchain.trust-refused",
            std::str::from_utf8(&buf[..n as usize]).unwrap(),
        ))
    }
}
pub(crate) fn number(raw: &str, label: &str) -> Result<u64> {
    let mut v = [0];
    if xtc::xtc_catalog_number(raw.as_bytes(), &mut v).unwrap() {
        Ok(v[0])
    } else {
        Err(refuse(
            "toolchain.trust-invalid",
            format!("invalid {label}"),
        ))
    }
}
pub(crate) fn digest(raw: &str, label: &str) -> Result<[u8; 32]> {
    let mut h = [0; 32];
    if xtc::xtc_catalog_digest(raw.as_bytes(), &mut h).unwrap() {
        Ok(h)
    } else {
        Err(refuse(
            "toolchain.trust-invalid",
            format!("invalid {label}"),
        ))
    }
}
fn append(dst: &mut Vec<u8>, f: impl Fn(&mut [u8]) -> u64) {
    let start = dst.len();
    let n = f(&mut []) as usize;
    dst.resize(start + n, 0);
    assert_eq!(n, f(&mut dst[start..]) as usize);
}
pub(crate) fn text(c: &VerifiedCatalog) -> String {
    let mut data = Vec::new();
    append(&mut data, |d| {
        xtc::xtc_catalog_title(
            c.releases.len() as u64,
            c.domain.as_bytes(),
            c.channel.as_bytes(),
            c.target.as_bytes(),
            c.head_sequence,
            c.pages_fetched as u64,
            c.has_more_pages,
            d,
        )
        .unwrap()
    });
    for r in &c.releases {
        append(&mut data, |d| {
            xtc::xtc_catalog_line(
                r.sequence,
                r.status == CatalogReleaseStatus::Withdrawn,
                r.commit.as_bytes(),
                r.version.is_some(),
                r.version.as_deref().unwrap_or_default().as_bytes(),
                r.core_sha256.as_bytes(),
                d,
            )
            .unwrap()
        });
    }
    String::from_utf8(data).unwrap()
}

pub(crate) fn checked(
    index: usize,
    head: &ReleaseHead,
    record_of: &mut impl FnMut(&ReleaseHead) -> Result<Vec<u8>>,
) -> Result<crate::release::CommitRecord> {
    let mut job = [0; 2];
    let mut dst = [0; 96];
    let mut record = Vec::new();
    let mut parsed: Option<crate::release::CommitRecord> = None;
    loop {
        let data = match &parsed {
            Some(row) => row.core_hash().as_bytes(),
            None => &record[..],
        };
        let op = xtc::xtc_catalog_row(
            index.try_into().unwrap(),
            head.sequence,
            head.record_sha256.as_bytes(),
            head.core_sha256.as_bytes(),
            data,
            &mut job,
            &mut dst,
        )
        .unwrap();
        match op {
            0 => return Ok(parsed.unwrap()),
            1 => record = record_of(head)?,
            2 => {
                parsed = Some(crate::release::CommitRecord::parse(
                    &record,
                    &head.commit,
                    Some(&head.target),
                )?)
            }
            3 | 4 => {
                let code = if op == 3 {
                    "toolchain.ledger-invalid"
                } else {
                    "toolchain.record-invalid"
                };
                return Err(refuse(
                    code,
                    std::str::from_utf8(&dst[..job[1] as usize]).unwrap(),
                ));
            }
            _ => unreachable!(),
        }
    }
}

pub(crate) fn key_ranks(ids: &[String], last: bool) -> (usize, Vec<u32>) {
    let mut order = vec![0; ids.len()];
    let mut ranks = vec![0; ids.len()];
    let count = xtc::xtc_catalog_keys(ids.concat().as_bytes(), last, &mut order, &mut ranks).unwrap();
    assert_ne!(count, u32::MAX);
    (count as usize, ranks)
}

pub(crate) fn verified(
    pages: &[crate::catalog::CatalogPage],
    root: u64,
    head: u64,
    hash: String,
) -> VerifiedCatalog {
    let mut rows = Vec::new();
    let mut ends = Vec::new();
    let mut older = Vec::new();
    for page in pages {
        rows.extend(&page.rows);
        ends.push(rows.len().try_into().unwrap());
        older.push(u8::from(page.prev_page_sha256.is_some()));
    }
    let seq: Vec<_> = rows.iter().map(|r| r.sequence).collect();
    let mut order = vec![0; rows.len()];
    let mut tmp = vec![0; rows.len()];
    let first = &pages[0];
    let mut meta = [root, head, first.issued_at, first.expires_at, 0, 0];
    assert!(xtc::xtc_catalog_verified(
        &older, &ends, &seq, &mut order, &mut tmp, &mut meta,
    ).unwrap());
    VerifiedCatalog {
        domain: first.domain.clone(),
        channel: first.channel.clone(),
        target: first.target.clone(),
        root_version: meta[0],
        head_sequence: meta[1],
        head_targets_sha256: hash,
        issued_at: meta[2],
        expires_at: meta[3],
        pages_fetched: meta[4].try_into().unwrap(),
        has_more_pages: meta[5] != 0,
        releases: order.into_iter().map(|i| rows[i as usize].clone()).collect(),
    }
}
