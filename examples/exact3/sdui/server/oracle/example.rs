mod example {
    use super::{bytes, lit, put, test};
    use std::collections::BTreeMap;
    include!(env!("EXAMPLE"));
    pub fn cases() {
        for (i, source) in [
            "{",
            "[]",
            "{}",
            r#"{"policies":null}"#,
            r#"{"policies":{}}"#,
            r#"{"policies":{"z":null,"a":"λ","b":["bad"],"c":""}}"#,
            r#"{"policies":{"index.html":"old","index.html":"new"}}"#,
        ]
        .into_iter()
        .enumerate()
        {
            let mut data = Vec::new();
            let code = match serde_json::from_str::<serde_json::Value>(source) {
                Err(_) => 1,
                Ok(value) if !value.is_object() => 2,
                Ok(value) => match value["policies"].as_object() {
                    None => 3,
                    Some(fields) => {
                        for (file, policy) in fields {
                            put(&mut data, file);
                            if let Some(s) = policy.as_str() {
                                put(&mut data, s)
                            } else {
                                data.extend(u32::MAX.to_le_bytes())
                            }
                        }
                        0
                    }
                },
            };
            test(
                "policies",
                i,
                format!(
                    "ss_check_policies(s: {},status: {code},expected: {})",
                    lit(source),
                    bytes(&data)
                ),
            );
        }
        let fixture = include_str!(concat!(
            env!("RUST_TREE"),
            "/sdui/server/tests/sdui_demo_e2e.rs"
        ));
        let query = fixture
            .split("await fetch(`")
            .find_map(|part| part.strip_prefix("${cfg.base}/api/action?"))
            .unwrap()
            .split('`')
            .next()
            .unwrap();
        let action = format!("/api/action?{query}");
        for (i, s) in [
            "/",
            "/index.html",
            "/widgets",
            "/widgets/",
            "/artifacts",
            "/section/finance",
            "///main.mjs",
            "?a=1&b=2&a=3",
            "?b=x&a=2&b=5&d&=v",
            "/api/test?hi+there=x+y%2B&%66=%zz",
            "/api/test?%F0%9F%8C%88=%ff%F0%9F%8C",
            "?a=%+f%a",
            "?z=ab=c&&k=&x=b?",
            "?a=é&b=%80%AB",
            "?a=%e0%80%80",
            &action,
        ]
        .iter()
        .enumerate()
        {
            let (path, map) = parse_query(s);
            let mut data = vec![];
            for (k, v) in map {
                put(&mut data, &k);
                put(&mut data, &v)
            }
            test(
                "query",
                i,
                format!(
                    "ss_check_query(s: {},n: {},pairs: {},site: {})",
                    lit(s),
                    path.len(),
                    bytes(&data),
                    lit(site_file(path))
                ),
            );
        }
        for (i, s) in [
            None,
            Some("host:9090"),
            Some("[::1]:80"),
            Some("[abc:d"),
            Some(""),
            Some("a:b:c"),
            Some("www"),
        ]
        .into_iter()
        .enumerate()
        {
            let headers = s
                .map(|v| ("host".into(), v.to_owned()))
                .into_iter()
                .collect();
            let host = request_host_name(&headers, "fallback");
            let len = if s.is_some() {
                host.len()
            } else {
                u32::MAX as usize
            };
            test(
                "host",
                i,
                format!(
                    "ss_request_host_name(host: {},present: {})=={len}",
                    lit(s.unwrap_or("")),
                    s.is_some()
                ),
            );
        }
    }
}
