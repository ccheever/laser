//! Terminal entry admission.
use super::{profile_view::View, CompileError};
use contract_syntax::File;
use exact_kernel_style::StyleId;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Treatment of a terminal row.
pub enum Admission {
    /// Accept cell lengths.
    Cell,
    /// Use the regular interpretation.
    Admit,
    /// Approximate on the host.
    Quantize,
}

/// Look up a style in the terminal column.
pub fn admission(row: StyleId) -> Option<Admission> {
    match cli_k::cli_admission(row.bit()).unwrap() {
        0 => Some(Admission::Cell),
        1 => Some(Admission::Admit),
        2 => Some(Admission::Quantize),
        u32::MAX => None,
        _ => unreachable!(),
    }
}

#[cfg(test)]
fn column() -> std::collections::HashMap<String, Admission> {
    StyleId::ALL
        .into_iter()
        .filter_map(|r| Some((r.name().into(), admission(r)?)))
        .collect()
}

pub(super) fn check(file: &File) -> Result<(), Vec<CompileError>> {
    let v = View::file(file, 3);
    v.run("terminal", |dst| {
        cli_k::cli_terminal_check(&v.data, dst).unwrap()
    })
}
