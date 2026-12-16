// Wrap calls made by unedited original tests in the disposable capture
// build. The stock methods and callbacks still compute every answer.
use crate::pieces::record_policy;
use serde_json::json;

impl Owners {
    pub fn parse(text: &str) -> Result<Self, String> {
        let v = Self::stock_parse(text);
        if Self::original() {
            record_policy(json!(["parse", text, &v]));
        }
        v
    }

    fn original() -> bool {
        let thread = std::thread::current();
        let name = thread.name().unwrap_or("");
        name.starts_with("queue::tests::growth::") || name.starts_with("queue::owner_coverage::")
    }

    pub(crate) fn shared_file(&self, file: &str) -> bool {
        let v = self.stock_shared_file(file);
        if Self::original() {
            record_policy(json!(["shared", self, file, v]));
        }
        v
    }

    pub(crate) fn authorize(
        &self,
        file: &str,
        reads: [Result<String, String>; 2],
        merged: Option<&Self>,
        submission: impl FnOnce() -> Result<String, String>,
        package: impl Fn(&str, bool) -> Option<String>,
    ) -> Vec<Result<Row, String>> {
        let mut submitted = None;
        let requests = std::cell::RefCell::new(Vec::new());
        let reply = self.stock_authorize(
            file,
            reads.clone(),
            merged,
            || {
                let v = submission();
                submitted = Some(v.clone());
                v
            },
            |name, old| {
                let result = package(name, old);
                requests
                    .borrow_mut()
                    .push((name.to_owned(), old, result.clone()));
                result
            },
        );
        if Self::original() {
            let asked = submitted.is_some();
            let [a, b] = reads;
            record_policy(json!([
                "auth",
                self,
                merged,
                file,
                [a, b, submitted.unwrap_or(Ok(String::new()))],
                asked,
                requests.into_inner(),
                reply
            ]));
        }
        reply
    }
}
