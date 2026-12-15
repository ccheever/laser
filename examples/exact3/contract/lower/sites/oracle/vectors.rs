// Extra test module for private access. All reference bodies and tests are unchanged.
use crate::{CaptureSites, Profile, Sites};
use contract_syntax::Span;

fn bytes(data: &[u8]) -> String {
    format!("b\"{}\"", data.iter().map(|b| match b {
        b' '..=b'~' if !matches!(b, b'"' | b'\\') => (*b as char).to_string(),
        _ => format!("\\x{b:02x}"),
    }).collect::<String>())
}

fn lower(source: &str, capture: CaptureSites) -> (exact_plan::Plan, Option<Sites>) {
    let file = contract_syntax::parse(source).unwrap();
    let checked = contract_types::check_all(&file, true, crate::tags::style, None).unwrap();
    let analysis = contract_analyze::check(&checked).unwrap();
    crate::lower_all(&checked, &analysis, None, capture, Profile::Web, None).unwrap()
}

fn check(sites: &Sites, count: usize) {
    let mut result = String::new();
    if let Err(e) = sites.check_regions(count, Span::default()) {
        result = format!("{}{}", e.id, e.message);
    }
    println!("VECTOR region cl_sites_test_counts(n: {count}, owners: {}, spans: {}, expected: {})",
             sites.regions.len(), sites.region_spans.len(), bytes(result.as_bytes()));
}

#[test]
fn harvest_sites() {
    for source in [FOUR_ARMS, SELECTIVE_MATCH] {
        let (plan, sites) = lower(source, CaptureSites::Mapped);
        let sites = sites.unwrap();
        let n = plan.regions.len();
        check(&sites, n);
        if source == FOUR_ARMS {
            for (owners, spans) in [(2,2), (1,0), (0,1)] {
                let mut cut = sites.clone();
                for _ in 0..owners { cut.regions.remove(2); }
                for _ in 0..spans { cut.region_spans.remove(2); }
                check(&cut, n);
            }
            let mut rng = 1243u32;
            for count in [0,1,5,10,99,100,u32::MAX] {
                rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
                let mut cut = sites.clone();
                cut.regions.truncate((rng%6) as usize);
                cut.region_spans.truncate(((rng>>8)%6) as usize);
                check(&cut, count as usize);
            }
        }
    }
}
