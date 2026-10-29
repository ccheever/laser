use laser_core::{Diagnostic, Json, SourceMap};
use std::io::Write;
pub(crate) fn record(kind: &str, revision: &str) -> Json {
    let mut record = Json::object();
    record.set("kind", kind);
    record.set("revision", revision);
    record
}
pub(crate) struct Output<'a> {
    writer: Option<&'a mut dyn Write>,
    application: Option<&'a mut dyn Write>,
    errors: Option<&'a mut dyn Write>,
    summary_writer: Option<&'a mut dyn Write>,
    summary: Option<String>,
    pub human: bool,
    records_to_stderr: bool,
    json_errors: bool,
    failed: bool,
}
impl<'a> Output<'a> {
    pub fn new(writer: &'a mut dyn Write, human: bool) -> Self {
        Self {
            writer: Some(writer),
            application: None,
            errors: None,
            summary_writer: None,
            summary: None,
            human,
            records_to_stderr: false,
            json_errors: false,
            failed: false,
        }
    }
    pub fn with_summary(writer: &'a mut dyn Write, errors: &'a mut dyn Write, human: bool) -> Self {
        Self {
            summary_writer: Some(errors),
            ..Self::new(writer, human)
        }
    }
    pub fn for_run(
        application: &'a mut dyn Write,
        errors: &'a mut dyn Write,
        records: Option<&'a mut dyn Write>,
        human: bool,
        records_to_stderr: bool,
        json_errors: bool,
    ) -> Self {
        Self {
            writer: records,
            application: Some(application),
            errors: Some(errors),
            summary_writer: None,
            summary: None,
            human,
            records_to_stderr,
            json_errors,
            failed: false,
        }
    }
    pub fn program(&mut self, bytes: &str) {
        if let Some(writer) = &mut self.application {
            self.failed |= writer.write_all(bytes.as_bytes()).is_err();
        }
    }
    pub fn run_error(&mut self, value: Json) {
        self.emit(value.clone());
        if self.records_to_stderr {
            return;
        }
        let message = if self.json_errors {
            value.to_string_compact()
        } else {
            human_record(&value)
        };
        if let Some(writer) = &mut self.errors {
            self.failed |= writeln!(writer, "{message}").is_err();
        }
    }
    pub fn failed(&self) -> bool {
        self.failed
    }
    pub fn flush(&mut self) {
        if let Some(summary) = self.summary.take() {
            if let Some(writer) = self.summary_writer.as_mut().or(self.errors.as_mut()) {
                self.failed |= writeln!(writer, "{summary}").is_err();
            }
        }
        for writer in [
            &mut self.writer,
            &mut self.application,
            &mut self.errors,
            &mut self.summary_writer,
        ]
        .into_iter()
        .flatten()
        {
            self.failed |= writer.flush().is_err();
        }
    }
    pub fn text(&mut self, text: &str) {
        if let Some(writer) = &mut self.writer {
            self.failed |= writeln!(writer, "{text}").is_err();
        }
    }
    pub fn emit(&mut self, value: Json) {
        let kind = value.get("kind").and_then(Json::as_str);
        let command = value.get("command").and_then(Json::as_str);
        if !self.human
            && !self.records_to_stderr
            && (kind == Some("summary") && matches!(command, Some("check" | "test"))
                || kind == Some("run") && self.json_errors)
        {
            self.summary = Some(human_record(&value));
        }
        if self.records_to_stderr {
            if let Some(writer) = &mut self.errors {
                self.failed |= writeln!(
                    writer,
                    "{}",
                    if self.human {
                        human_record(&value)
                    } else {
                        value.to_string_compact()
                    }
                )
                .is_err();
            }
            return;
        }
        if self.writer.is_none() {
            return;
        }
        if self.human {
            self.text(&human_record(&value));
        } else {
            self.text(&value.to_string_compact());
        }
    }
    pub fn diagnostic(&mut self, diagnostic: &Diagnostic, sources: &SourceMap, revision: &str) {
        if self.errors.is_some() {
            self.emit(diagnostic.to_json(sources, revision));
            if self.records_to_stderr {
                return;
            }
            let writer = self.errors.as_mut().unwrap();
            let mut out = Output::new(*writer, !self.json_errors);
            out.diagnostic(diagnostic, sources, revision);
            self.failed |= out.failed();
            return;
        }
        if self.human {
            let message = diagnostic.to_human(sources);
            self.text(&message);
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
    // @ref LLP 0001.003#32-the-trace — keep every event and its task visible in human output
    if let (Some(task), Some(seq)) = (value.get("task"), value.get("seq")) {
        let fields = value
            .as_object()
            .unwrap_or_default()
            .iter()
            .filter(|(key, _)| !matches!(key.as_str(), "kind" | "task" | "seq" | "revision"))
            .map(|(key, value)| format!("{key}={}", human_value(value)))
            .collect::<Vec<_>>()
            .join(", ");
        return format!(
            "{} task {} (seq {}): {fields}",
            field("kind"),
            human_value(task),
            human_value(seq)
        );
    }
    match field("kind") {
        "summary" if field("command") == "build" && !field("binary").is_empty() => {
            format!("build: {}", field("binary"))
        }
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
        "verify" if field("status") == "equal" => format!(
            "equal ({} tests)",
            value.get("count").and_then(Json::as_i64).unwrap_or(0)
        ),
        "verify" if field("status") == "outside" => field("reason").to_string(),
        "verify" => format!(
            "verify: {} at test {}\nPilot: {}\nLean: {}",
            field("status"),
            value
                .get("index")
                .map(Json::to_string_compact)
                .unwrap_or_default(),
            value
                .get("pilot")
                .map(Json::to_string_compact)
                .unwrap_or_default(),
            value
                .get("lean")
                .map(Json::to_string_compact)
                .unwrap_or_default()
        ),
        "why" => format!("{}\n{}", field("code"), field("text")),
        "help" | "audit" | "tile" => field("text").into(),
        "version" => format!("laser {}", field("version")),
        "error" => format!("error: {}", field("message")),
        "diagnostic" => format!(
            "{}[{}]: {}",
            field("severity"),
            field("code"),
            field("message")
        ),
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
                if value.get("check").and_then(Json::as_bool) == Some(true) {
                    "would format"
                } else {
                    "formatted"
                }
            } else {
                "unchanged"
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

fn human_value(value: &Json) -> String {
    match value {
        Json::Null => "none".into(),
        Json::Object(fields) => format!(
            "({})",
            fields
                .iter()
                .map(|(key, value)| format!("{key}={}", human_value(value)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Json::Array(items) => format!(
            "[{}]",
            items.iter().map(human_value).collect::<Vec<_>>().join(", ")
        ),
        // Quoting strings also escapes embedded newlines so one event stays on one line.
        value => value.to_string_compact(),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn traces_render_one_prose_line_without_changing_json_bytes() {
        for kind in [
            "value",
            "error",
            "trap",
            "domain",
            "effect",
            "notify",
            "resource",
            "retire",
            "task",
            "region",
            "promote",
            "retention",
            "enforcement",
        ] {
            let text = format!(
                r#"{{"kind":"{kind}","task":2,"seq":7,"action":"close","detail":{{"message":"first\nsecond","ids":[1,null]}},"revision":"sha256:fixture"}}"#
            );
            let value = Json::parse(&text).unwrap();
            let mut bytes = Vec::new();
            Output::new(&mut bytes, false).emit(value.clone());
            assert_eq!(String::from_utf8(bytes).unwrap(), format!("{text}\n"));
            let mut bytes = Vec::new();
            Output::new(&mut bytes, true).emit(value);
            let human = String::from_utf8(bytes).unwrap();
            assert_eq!(human.lines().count(), 1);
            assert_eq!(
                human,
                format!(
                    "{kind} task 2 (seq 7): action=\"close\", detail=(message=\"first\\nsecond\", ids=[1, none])\n"
                )
            );
        }
    }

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
