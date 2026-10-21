//! The diagnostic record every phase emits.
//!
//! Codes are stable word codes (`E_`, `W_`, `N_` families) that consumers
//! branch on; renaming one is a breaking change. Every error has a `why`
//! page. A rewrite is included only when it is mechanical; a guess is omitted
//! and the record says why.
//! @ref LLP 0001.003#21-the-diagnostic-record — record shape and rules

use crate::json::Json;
use crate::source::SourceMap;
use crate::span::Span;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Severity {
    Error,
    Warning,
    Note,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Note => "note",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RewriteEdit {
    pub span: Span,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rewrite {
    pub edits: Vec<RewriteEdit>,
    pub explains: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Related {
    pub span: Span,
    pub note: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: &'static str,
    pub severity: Severity,
    pub span: Span,
    pub message: String,
    /// Stable entry in the surface-divergence ledger, when a Rust prior caused the error.
    pub divergence: Option<&'static str>,
    pub rewrite: Option<Rewrite>,
    /// Present when `rewrite` is `None` because a fix needs the author's intent.
    pub no_rewrite_reason: Option<String>,
    pub related: Vec<Related>,
}

impl Diagnostic {
    pub fn error(code: &'static str, span: Span, message: impl Into<String>) -> Diagnostic {
        Diagnostic::new(code, Severity::Error, span, message)
    }

    pub fn warning(code: &'static str, span: Span, message: impl Into<String>) -> Diagnostic {
        Diagnostic::new(code, Severity::Warning, span, message)
    }

    pub fn note(code: &'static str, span: Span, message: impl Into<String>) -> Diagnostic {
        Diagnostic::new(code, Severity::Note, span, message)
    }

    pub fn new(
        code: &'static str,
        severity: Severity,
        span: Span,
        message: impl Into<String>,
    ) -> Diagnostic {
        debug_assert!(
            code.starts_with("E_") || code.starts_with("W_") || code.starts_with("N_"),
            "diagnostic code {code} is not in a known family"
        );
        Diagnostic {
            code,
            severity,
            span,
            message: message.into(),
            divergence: None,
            rewrite: None,
            no_rewrite_reason: None,
            related: Vec::new(),
        }
    }

    pub fn with_rewrite(mut self, rewrite: Rewrite) -> Diagnostic {
        self.rewrite = Some(rewrite);
        self.no_rewrite_reason = None;
        self
    }

    pub fn with_divergence(mut self, id: &'static str) -> Diagnostic {
        self.divergence = Some(id);
        self
    }

    pub fn needs_intent(mut self, reason: impl Into<String>) -> Diagnostic {
        self.rewrite = None;
        self.no_rewrite_reason = Some(reason.into());
        self
    }

    pub fn with_related(mut self, span: Span, note: impl Into<String>) -> Diagnostic {
        self.related.push(Related {
            span,
            note: note.into(),
        });
        self
    }

    pub fn is_error(&self) -> bool {
        self.severity == Severity::Error
    }

    /// The JSON-lines record. `revision` names the inputs the diagnostic
    /// describes; the caller computes it.
    pub fn to_json(&self, sm: &SourceMap, revision: &str) -> Json {
        let mut o = Json::object();
        o.set("kind", "diagnostic");
        o.set("code", self.code);
        o.set("severity", self.severity.as_str());
        o.set("revision", revision);
        o.set("span", span_json(sm, self.span));
        o.set("message", self.message.as_str());
        if let Some(id) = self.divergence {
            o.set("divergence", id);
        }
        match &self.rewrite {
            Some(r) => {
                let mut rj = Json::object();
                rj.set(
                    "edits",
                    Json::Array(
                        r.edits
                            .iter()
                            .map(|e| {
                                let mut ej = Json::object();
                                ej.set("span", span_json(sm, e.span));
                                ej.set("text", e.text.as_str());
                                ej
                            })
                            .collect(),
                    ),
                );
                rj.set("explains", r.explains.as_str());
                o.set("rewrite", rj);
            }
            None => {
                o.set("rewrite", Json::Null);
                if let Some(reason) = &self.no_rewrite_reason {
                    o.set("reason", reason.as_str());
                }
            }
        }
        o.set(
            "related",
            Json::Array(
                self.related
                    .iter()
                    .map(|r| {
                        let mut rj = Json::object();
                        rj.set("span", span_json(sm, r.span));
                        rj.set("note", r.note.as_str());
                        rj
                    })
                    .collect(),
            ),
        );
        o.set("why", format!("laser why {}", self.code));
        o
    }

    /// One-line human rendering: `path:line:col: error[CODE]: message`.
    pub fn to_human(&self, sm: &SourceMap) -> String {
        let p = sm.pos(self.span.file, self.span.start);
        let mut s = format!(
            "{}:{}:{}: {}[{}]: {}",
            sm.path(self.span.file),
            p.line,
            p.col,
            self.severity.as_str(),
            self.code,
            self.message
        );
        if let Some(id) = self.divergence {
            if let Some(d) = crate::divergence::LEDGER.iter().find(|d| d.id == id) {
                s.push_str(&format!(" (divergence {id}: {}; {})", d.laser, d.reason));
            } else {
                s.push_str(&format!(" (divergence {id}: unknown ledger entry)"));
            }
        }
        for r in &self.related {
            let rp = sm.pos(r.span.file, r.span.start);
            s.push_str(&format!(
                "\n  note: {}:{}:{}: {}",
                sm.path(r.span.file),
                rp.line,
                rp.col,
                r.note
            ));
        }
        if let Some(rw) = &self.rewrite {
            s.push_str(&format!("\n  fix: {}", rw.explains));
        }
        s
    }
}

/// `{"file":"a.lsr","start":[line,col],"end":[line,col]}`
pub fn span_json(sm: &SourceMap, span: Span) -> Json {
    let s = sm.pos(span.file, span.start);
    let e = sm.pos(span.file, span.end);
    let mut o = Json::object();
    o.set("file", sm.path(span.file));
    o.set(
        "start",
        Json::Array(vec![Json::from(s.line as i64), Json::from(s.col as i64)]),
    );
    o.set(
        "end",
        Json::Array(vec![Json::from(e.line as i64), Json::from(e.col as i64)]),
    );
    o
}

/// Collects diagnostics from one phase. Phases never stop at the first
/// failure; they push and continue, so one run reports every independent
/// cause. @ref LLP 0001.003#21-the-diagnostic-record — report all failures
#[derive(Clone, Debug, Default)]
pub struct Diagnostics {
    pub items: Vec<Diagnostic>,
}

impl Diagnostics {
    pub fn new() -> Diagnostics {
        Diagnostics::default()
    }

    pub fn push(&mut self, d: Diagnostic) {
        self.items.push(d);
    }

    pub fn error(&mut self, code: &'static str, span: Span, message: impl Into<String>) {
        self.push(Diagnostic::error(code, span, message));
    }

    pub fn has_errors(&self) -> bool {
        self.items.iter().any(Diagnostic::is_error)
    }

    pub fn error_count(&self) -> usize {
        self.items.iter().filter(|d| d.is_error()).count()
    }

    pub fn extend(&mut self, other: Diagnostics) {
        self.items.extend(other.items);
    }

    /// Stable order for output: by file, then start offset, then code.
    pub fn sort(&mut self) {
        self.items.sort_by(|a, b| {
            (a.span.file, a.span.start, a.span.end, a.code).cmp(&(
                b.span.file,
                b.span.start,
                b.span.end,
                b.code,
            ))
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divergence_is_optional_and_renders_in_both_formats() {
        let mut sources = SourceMap::new();
        let file = sources.add("example.lsr", ";");
        let diagnostic = Diagnostic::error(
            "E_UNEXPECTED_CHARACTER",
            Span::new(file, 0, 1),
            "no semicolons",
        );
        assert_eq!(diagnostic.divergence, None);
        assert!(
            diagnostic
                .to_json(&sources, "revision")
                .get("divergence")
                .is_none()
        );
        assert!(!diagnostic.to_human(&sources).contains("divergence"));

        let diagnostic = diagnostic.with_divergence("D001");
        assert_eq!(
            diagnostic
                .to_json(&sources, "revision")
                .get("divergence")
                .and_then(Json::as_str),
            Some("D001")
        );
        let rendered = diagnostic.to_human(&sources);
        assert!(
            rendered.contains("(divergence D001: newline terminates; no ;"),
            "{rendered}"
        );
        assert!(rendered.contains("one spelling per construct"));
        assert_eq!(diagnostic.code, "E_UNEXPECTED_CHARACTER");
    }
}
