mod example {
    use super::{bytes, lit, put, test};
    use std::collections::BTreeMap;
    include!(env!("EXAMPLE"));
    pub fn cases() {
        let fixture = include_str!(concat!(
            env!("LANE_ROOT"),
            "/rust/sdui/server/tests/sdui_demo_e2e.rs"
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
