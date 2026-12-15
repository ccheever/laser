// The crate and its tests are also run without observation. This extra
// driver records the calls made by their fixtures in declaration order.
struct Design(exact_static_web::Design);
impl std::ops::Deref for Design {
    type Target = exact_static_web::Design;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
fn observe(kind: &str, input: serde_json::Value, output: serde_json::Value) {
    use std::io::Write;
    let row = serde_json::json!([std::thread::current().name(), kind, input, output]);
    let mut sink = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::env::var_os("DESIGN_CAPTURE").unwrap())
        .unwrap();
    writeln!(sink, "{row}").unwrap();
}
impl Design {
    fn read(app: &std::path::Path) -> Result<Self, String> {
        Self::open(app, None)
    }
    fn read_fragment(app: &std::path::Path, mount: &str) -> Result<Self, String> {
        Self::open(app, Some(mount))
    }
    fn open(app: &std::path::Path, mount: Option<&str>) -> Result<Self, String> {
        let result = match mount {
            Some(m) => exact_static_web::Design::read_fragment(app, m),
            None => exact_static_web::Design::read(app),
        };
        let read = |s: &str| std::fs::read_to_string(app.join(s)).ok();
        observe(
            "read",
            serde_json::json!([
                mount,
                read("app.contract"),
                read("app.forma"),
                read("app.json")
            ]),
            serde_json::json!(result
                .as_ref()
                .map(|r| (r.source(), r.selected_design().map(|(_, s)| s)))),
        );
        result.map(Self)
    }
    fn publish(&mut self, out: &std::path::Path) -> exact_op::Envelope {
        let result = self.0.publish(out);
        observe(
            "publish",
            serde_json::json!(self.source()),
            serde_json::json!(result.exit_code),
        );
        result
    }
    fn prepare_source(&self, src: &str) -> Result<serde_json::Value, String> {
        let result = self.0.prepare_source(src);
        observe("source", serde_json::json!(src), serde_json::json!(result));
        result
    }
    fn prepare_token_edit(
        &self,
        name: &str,
        value: &str,
    ) -> Result<exact_static_web::TokenEdit, String> {
        let result = self.0.prepare_token_edit(name, value);
        observe(
            "token",
            serde_json::json!([name, value]),
            serde_json::json!(result
                .as_ref()
                .map(|r| (r.design(), r.requires_reopen(), &r.table))),
        );
        result
    }
    fn prepare_ranged_token_edit(
        &self,
        name: &str,
        value: &str,
        range: Option<&exact_session_host::DialRange>,
    ) -> Result<exact_static_web::TokenEdit, String> {
        let result = self.0.prepare_ranged_token_edit(name, value, range);
        observe(
            "range",
            serde_json::json!([name, value, range.map(|r| (&r.bounds, &r.step))]),
            serde_json::json!(result
                .as_ref()
                .map(|r| (r.design(), r.requires_reopen(), &r.table))),
        );
        result
    }
}
