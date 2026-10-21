use laser_core::{Diagnostic, Json, SourceMap};
use std::io::Write;
pub(crate) fn record(kind: &str, revision: &str) -> Json {
    let mut record = Json::object();
    record.set("kind", kind);
    record.set("revision", revision);
    record
}
pub(crate) struct Output<'a> {
    writer: &'a mut dyn Write,
    pub human: bool,
    failed: bool,
}
impl<'a> Output<'a> {
    pub fn new(writer: &'a mut dyn Write, human: bool) -> Self {
        Self {
            writer,
            human,
            failed: false,
        }
    }
    pub fn failed(&self) -> bool {
        self.failed
    }
    pub fn flush(&mut self) {
        self.failed |= self.writer.flush().is_err();
    }
    pub fn text(&mut self, text: &str) {
        self.failed |= writeln!(self.writer, "{text}").is_err();
    }
    pub fn raw(&mut self, text: &str) {
        self.failed |= self.writer.write_all(text.as_bytes()).is_err();
    }
    pub fn emit(&mut self, value: Json) {
        if self.human {
            self.text(&human_record(&value));
        } else {
            self.text(&value.to_string_compact());
        }
    }
    pub fn diagnostic(&mut self, diagnostic: &Diagnostic, sources: &SourceMap, revision: &str) {
        if self.human {
            self.text(&diagnostic.to_human(sources));
            let source = sources.get(diagnostic.span.file);
            let pos = source.pos(diagnostic.span.start);
            self.text(&format!("  {}", source.line_text(pos.line)));
            let padding = source
                .line_text(pos.line)
                .chars()
                .take(pos.col.saturating_sub(1) as usize)
                .map(|c| if c == '\t' { '\t' } else { ' ' })
                .collect::<String>();
            self.text(&format!("  {}^", padding));
        } else {
            self.emit(diagnostic.to_json(sources, revision));
        }
    }
}
fn human_record(value: &Json) -> String {
    let field = |key| value.get(key).and_then(Json::as_str).unwrap_or("");
    match field("kind") {
        "summary" if field("command") == "test" => format!(
            "test: {} passed, {} failed, {} error(s)",
            value.get("passed").and_then(Json::as_i64).unwrap_or(0),
            value.get("failed").and_then(Json::as_i64).unwrap_or(0),
            value.get("errors").and_then(Json::as_i64).unwrap_or(0),
        ),
        "summary" => format!(
            "{}: {} error(s), {} warning(s)",
            field("command"),
            value.get("errors").and_then(Json::as_i64).unwrap_or(0),
            value.get("warnings").and_then(Json::as_i64).unwrap_or(0)
        ),
        "why" => format!("{}\n{}", field("code"), field("text")),
        "help" => field("text").into(),
        "version" => format!("laser {}", field("version")),
        "error" => format!("error: {}", field("message")),
        "run" => format!("run: {} {}", field("status"), field("message"))
            .trim()
            .into(),
        "test" => format!(
            "test {}: {} {}",
            field("name"),
            field("status"),
            field("message")
        )
        .trim()
        .into(),
        "fmt" => format!(
            "{}: {} ({} identities assigned)",
            field("file"),
            if value.get("changed").and_then(Json::as_bool) == Some(true) {
                "formatting differs"
            } else {
                "formatted"
            },
            value
                .get("ids_assigned")
                .and_then(Json::as_i64)
                .unwrap_or(0)
        ),
        "enforcement" => format!("{}: {}", field("rule"), field("mode")),
        _ => value.to_string_compact(),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn diagnostic_json_and_human_include_the_location() {
        let mut sm = SourceMap::new();
        let file = sm.add("synthetic.lsr", "let λ = false\n");
        let d = Diagnostic::error(
            "E_TYPE_MISMATCH",
            laser_core::Span::new(file, 4, 6),
            "expected i53",
        );
        let mut bytes = Vec::new();
        Output::new(&mut bytes, false).diagnostic(&d, &sm, "revision");
        let j = Json::parse(std::str::from_utf8(&bytes).unwrap()).unwrap();
        assert_eq!(
            j.get("code").and_then(Json::as_str),
            Some("E_TYPE_MISMATCH")
        );
        assert_eq!(j.get("revision").and_then(Json::as_str), Some("revision"));
        bytes.clear();
        Output::new(&mut bytes, true).diagnostic(&d, &sm, "revision");
        assert_eq!(
            String::from_utf8(bytes).unwrap(),
            "synthetic.lsr:1:5: error[E_TYPE_MISMATCH]: expected i53\n  let λ = false\n      ^\n"
        );
    }
}
