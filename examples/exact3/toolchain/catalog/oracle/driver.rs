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
