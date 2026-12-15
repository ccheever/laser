use super::*;
use a::delivery::*;
include!("adapter/delivery_wire.rs");
pub fn harvest() {
    let mut f = Cases::new("delivery");
    for (tag, authority) in [
        BuildAuthority::PRODUCTION,
        BuildAuthority::development_linked(),
    ]
    .into_iter()
    .enumerate()
    {
        f.case(
            6,
            [u8::try_from(tag).unwrap()],
            [authority.is_development() as u8],
        );
    }
    for n in [1048575u32,1048576,1048577] {
        let doc = r#"{"embedded":{"trust":"development"}}"#;
        let padded = format!("{doc}{}", " ".repeat(n as usize-doc.len()));
        f.case(7,n.to_le_bytes(),[production(&padded) as u8]);
    }
    let def = Delivery::default();
    f.case(3, [], wire(&def));
    let selected = Delivery {
        stream: "prod/abc".into(),
        seq: 73,
        ..def.clone()
    };
    let owned = Delivery {
        stream: "prod/abc".into(),
        seq: 12,
        ..def.clone()
    };
    let extra = Delivery {
        seq: u64::MAX,
        sunset: Some("soon".into()),
        interpreted: vec!["x".into(), "π".into()],
        staged: true,
        ..selected.clone()
    };
    let mut cases = include!(concat!(env!("PA_WORK"), "/delivery_cases.rs")).to_vec();
    cases.extend([
        "",
        r#"{"id":"\u+041","embedded":{"trust":"development"}}"#,
        r#"{"id":"\u00F1","embedded":{"trust":"development"}}"#,
        r#"{"id":"\u00g1"}"#,
        r#"{"id":"\u00f1"}"#,
        r#"{"embedded":{"trust":"developmentX"}}"#,
        r#"{"inputs":{"store":{"L":""}},"id":42}"#,
        "not json at all",
        "{\"id\":",
        "{not valid json",
        "{\"embedded\":{\"trust\":\"development\",\"x\":\"\n\"}}",
        r#"{"embedded":{"trust":"devel\u006fpment"}}"#,
        r#"{"inputs":{"store":{"L":"Êxx"},"executors":["\n","\t",]},"id":"\u03c0"}"#,
    ]);
    for bad in ["null", "-1", "41.5", "18446744073709551616"] {
        cases.push(Box::leak(
            format!(r#"{{"embedded":{{"seq":{bad}}},"artifacts":[{{"seq":999}}]}}"#)
                .into_boxed_str(),
        ));
    }
    for i in random().take(12) {
        cases.push(Box::leak(
            format!(r#"{{"embedded":{{"seq":{i}}}}}"#).into_boxed_str(),
        ))
    }
    for v in [&def, &selected, &extra] {
        for k in FIELDS.into_iter().chain(["nope"]) {
            f.case(4, args(v, k), value(v.field(k)))
        }
    }
    f.case(
        2,
        [1],
        [development_admitted(None, BuildAuthority::development_linked()) as u8],
    );
    for s in cases {
        f.case(0, s, refuse_analysis(s).err().unwrap_or(""));
        f.case(1, s, [production(s) as u8]);
        for (i, k) in [
            BuildAuthority::PRODUCTION,
            BuildAuthority::development_linked(),
        ]
        .into_iter()
        .enumerate()
        {
            f.case(
                2,
                [&[i as u8][..], s.as_bytes()].concat(),
                [development_admitted(Some(s), k) as u8],
            )
        }
        for v in [&def, &selected, &owned] {
            f.case(5, args(v, s), wire(&v.with_compat(s)))
        }
    }
}
