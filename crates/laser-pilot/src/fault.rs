use laser_core::{FileId, Span};

#[derive(Clone, Debug, PartialEq)]
pub struct Trap {
    pub code: &'static str,
    pub message: String,
    pub span: Span,
    pub subexpressions: Vec<laser_core::Json>,
}

pub type RuntimeResult<T> = Result<T, Trap>;

impl Trap {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            span: Span::new(FileId(0), 0, 0),
            subexpressions: vec![],
        }
    }

    pub fn at(mut self, span: Span) -> Self {
        self.span = span;
        self
    }

    pub(crate) fn unsupported(message: impl Into<String>) -> Self {
        Self::new("E_UNSUPPORTED", message)
    }

    pub(crate) fn type_error(expected: &str) -> Self {
        Self::new("E_TYPE_MISMATCH", format!("expected {expected}"))
    }
}
