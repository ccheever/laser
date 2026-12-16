use exact_engine_api::{CapabilityInfo, Verdict, Work};
use serde_json::Value;

pub fn released(w: &Work<CapabilityInfo>) -> Value {
    let mut scratch = vec![0; 3 * w.body.len()];
    let mut dst =
        vec![0; 128 + 6 * (w.target.len() + w.method.len() + w.url.len() + scratch.len())];
    let len = crate::k::ses_cli_released(
        w.capability.ticket,
        w.target.as_bytes(),
        w.method.as_bytes(),
        w.url.as_bytes(),
        w.forced,
        &w.body,
        &mut scratch,
        &mut dst,
    )
    .unwrap();
    assert!(len > 0);
    serde_json::from_slice(&dst[..len as usize]).unwrap()
}

pub fn settled_at(
    checkpoint: &str,
    url: &str,
    released: &[Value],
    cancelled: &[u64],
    verdict: Option<Verdict>,
    cause: Option<&str>,
) -> (Value, String) {
    let mut work = vec![];
    let mut ends = vec![];
    for item in released {
        serde_json::to_writer(&mut work, item).unwrap();
        ends.push(u32::try_from(work.len()).unwrap());
    }
    let code = verdict.map_or(22, |v| {
        Verdict::ALL.iter().position(|k| *k == v).unwrap() as u32
    });
    let why = cause.unwrap_or("");
    let n = 256 + 6 * (url.len() + checkpoint.len() + why.len()) + cancelled.len() * 22;
    let mut dst = vec![0; n + work.len() + ends.len()];
    let mut text = vec![0; n];
    let mut sizes = [0; 2];
    let status = crate::k::ses_cli_settled_at(
        checkpoint.as_bytes(),
        url.as_bytes(),
        &work,
        &ends,
        cancelled,
        code,
        cause.is_some(),
        why.as_bytes(),
        &mut dst,
        &mut text,
        &mut sizes,
    )
    .unwrap();
    assert_eq!(status, 0);
    assert!(sizes[0] > 0 && sizes[1] > 0);
    (
        serde_json::from_slice(&dst[..sizes[0] as usize]).unwrap(),
        String::from_utf8(text[..sizes[1] as usize].to_vec()).unwrap(),
    )
}
