use std::collections::BTreeMap;
use std::io::Write;
struct DemoState {
    revision: u32,
    server_clicks: u32,
    include_unknown: bool,
}
include!(env!("HTTP_SOURCE"));
include!(env!("HTTP_INTEGRITY"));
fn bytes(b: &[u8]) -> String {
    format!(
        "b\"{}\"",
        b.iter().map(|v| format!("\\x{v:02x}")).collect::<String>()
    )
}
fn test(label: &str, i: usize, expr: String) {
    println!("pub fn test_ss_{label}_{i}() -> bool:\n\treturn {expr}")
}
include!("messages.rs");
include!("scope.rs");
include!("hub.rs");
include!("request.rs");
include!("parser_messages.rs");
fn main() {
    for (i, (args, local)) in [
        (vec![], 8787),
        (vec!["--port", "0"], 43112),
        (vec!["--bind", "0.0.0.0", "--port", "+12"], 12),
        (vec!["--bind", "localhost", "--port", "65534"], 65534),
        (
            vec!["unused", "--port", "01", "--port", "456", "--bind", "::1"],
            456,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut data = vec![];
        for arg in &args {
            data.push(arg.len() as u8);
            data.extend(arg.as_bytes())
        }
        let (port, bind, second, display) = startup(&args, local);
        let code = 4;
        test("boot",i,format!("ss_check_boot(args: {},local: {local},port: {port},bind: {},second: {second},display: {},code: {code})",bytes(&data),bytes(bind.as_bytes()),bytes(display.as_bytes())));
    }
    for (i, rel) in [
        "index.html",
        "artifacts/index.html",
        "app.mjs",
        "x.js",
        ".css",
        "a.json",
        "",
        ".js",
        "a.jso",
        "X.CSS",
    ]
    .into_iter()
    .enumerate()
    {
        let policy = "frame-src 'none'; key; frame-src 'none'";
        let host = "http://localhost:9191";
        let (mime, value) = static_fields(rel, &policy.to_string(), host);
        test(
            "static",
            i,
            format!(
                "ss_check_site(rel: {},mime: {},source: {},host: {},port: 0,expected: {})",
                bytes(rel.as_bytes()),
                bytes(mime.as_bytes()),
                bytes(policy.as_bytes()),
                bytes(host.as_bytes()),
                bytes(value.as_bytes())
            ),
        );
    }
    for (i, contract) in [
        "no url",
        "https://sdui-demo.example/api/screen",
        "λ https://sdui-demo.example/api/screen ? https://sdui-demo.example/api/screen!",
        "",
    ]
    .into_iter()
    .enumerate()
    {
        let host = "127.0.0.1";
        let value = endpoint(contract, host, 65535);
        test("endpoint",i,format!("ss_check_site(rel: b\"\",mime: b\"\",source: {},host: {},port: 65535,expected: {})",bytes(contract.as_bytes()),bytes(host.as_bytes()),bytes(value.as_bytes())));
    }
    messages();
    scope::cases();
    hub_cases();
    requests();
    parser_messages();
    for (i, (section, accept, epoch, id, seq)) in [
        (
            "finance",
            "application/vnd.exact.x3rs+stream",
            "42",
            "0x1ff",
            "3",
        ),
        ("study", "text/html", "0", "10", "0"),
        (
            "other",
            "a,application/vnd.exact.x3rs+stream;q=1",
            "-2",
            "0x0xFE",
            "01",
        ),
        ("", "", "", "ff", ""),
        (
            "study",
            "a",
            "18446744073709551615",
            "18446744073709551615",
            "+123",
        ),
        (
            "overview",
            "application/vnd.exact.x3rs",
            "18446744073709551616",
            "0x10000000000000000",
            "18446744073709551616",
        ),
        (
            "finance",
            "application/vnd.exact.x3rs+stream",
            "+1",
            "+A",
            "-1",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let query = BTreeMap::from([("section".to_string(), section.to_string())]);
        let headers = BTreeMap::from([
            ("accept".to_string(), accept.to_string()),
            ("x-exact-push-epoch".into(), epoch.into()),
            ("x-exact-skeleton-id".into(), id.into()),
            ("x-exact-last-seq".into(), seq.into()),
        ]);
        let (sec, stream, e, h, q) = negotiate(&headers, &query);
        let flags =
            32 + match sec {
                "finance" => 1,
                "study" => 2,
                _ => 0,
            } + 4 * stream as u32
                + 8 * e.is_some() as u32
                + 16 * h.is_some() as u32
                + 32 * q.is_some() as u32;
        test("http",i,format!("ss_check_http(section: {},accept: {},epoch: {},id: {},seq: {},flags: {flags},a: {},b: {},c: {})",bytes(section.as_bytes()),bytes(accept.as_bytes()),bytes(epoch.as_bytes()),bytes(id.as_bytes()),bytes(seq.as_bytes()),e.unwrap_or(0),h.unwrap_or(0),q.unwrap_or(0)));
    }
    for (i, n) in [0, 1, 15, 16, 255, 256, 511].into_iter().enumerate() {
        let data: Vec<_> = (0..n).map(|i| i as u8).collect();
        let mut result = vec![];
        write_http_chunk(&mut result, &data).unwrap();
        test(
            "chunk",
            i,
            format!(
                "ss_check_chunk(data: {},expected: {})",
                bytes(&data),
                bytes(&result)
            ),
        );
    }
    let mut st = DemoState {
        revision: 1,
        server_clicks: 0,
        include_unknown: false,
    };
    for (i, name) in [
        "refresh_feed",
        "bump_counter",
        "toggle_unknown",
        "other",
        "toggle_unknown",
    ]
    .into_iter()
    .enumerate()
    {
        let (rev, clicks, flag) = (st.revision, st.server_clicks, st.include_unknown);
        let rotate = action(&mut st, name);
        test("action",i,format!("ss_check_action(name: {},rev: {rev},clicks: {clicks},flag: {},r: {},c: {},f: {},rotate: {})",bytes(name.as_bytes()),flag as u32,st.revision,st.server_clicks,st.include_unknown as u32,1+rotate as u32));
    }
    for (i, path) in [
        "/",
        "/api/meta",
        "/api/resource-screen",
        "/api/screen",
        "/api/stream",
        "/api/action",
        "/api/widget/mortgage",
        "/api/widget/quiz",
        "/api/widget/math-diagram",
        "/api/artifact/html",
        "/artifact/pendulum",
    ]
    .into_iter()
    .enumerate()
    {
        for (j, (method, sandbox)) in [("POST", false), ("GET", false), ("GET", true)]
            .into_iter()
            .enumerate()
        {
            let result = route(path, method, sandbox);
            test(
                "route",
                i * 3 + j,
                format!(
                    "ss_route(path: {},method: {},sandbox: {sandbox})=={result}",
                    bytes(path.as_bytes()),
                    bytes(method.as_bytes())
                ),
            );
        }
    }
}
