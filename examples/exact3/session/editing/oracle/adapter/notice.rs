impl Refusal {
    fn edit_refusal(&self) -> (u32, &str, Option<&exact_diag::Range>) {
        match self {
            Self::Type(m) => (1, m, None),
            Self::Target(m) => (2, m, None),
            Self::TargetAt(m, r) => (3, m, Some(r)),
            Self::Compile(m) => (4, m, None),
            Self::Expectation(m, r) => (5, m, Some(r)),
        }
    }

    pub fn message(&self) -> &str {
        self.edit_refusal().1
    }

    pub fn diagnostic(&self) -> exact_diag::Diagnostic {
        let (tag, message, range) = self.edit_refusal();
        edit_notice(tag, message, range)
    }
}

fn edit_notice(tag: u32, text: &str, range: Option<&exact_diag::Range>) -> exact_diag::Diagnostic {
    use exact_diag::{ids, Applicability, Diagnostic, Fix};
    let mut dst = vec![0; 128];
    let mut ends = [0; 10];
    let code = loop {
        let code = k::ses_edit_diagnostic(tag, text.as_bytes(), &mut ends, &mut dst).unwrap();
        if code != -1 {
            break u64::try_from(code).unwrap();
        }
        assert!(dst.len() < u32::MAX as usize);
        dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize), 0);
    };
    dst.truncate(code as u32 as usize);
    let s = std::str::from_utf8(&dst).unwrap();
    let at = |i: usize| &s[ends[i - 1] as usize..ends[i] as usize];
    let id = ids::ALL
        .iter()
        .find(|id| id.name == at(3))
        .unwrap();
    let argv = (6..6 + (code >> 32) as usize).map(at);
    let mut value =
        Diagnostic::new(*id, &s[..ends[2] as usize])
            .lost(at(4))
            .fix(Fix::command(at(5), Applicability::None, argv));
    if ends[1] != 0 {
        value.range = Some(range.unwrap().clone());
    }
    value
}

pub fn no_selection(reason: impl std::fmt::Display) -> exact_diag::Diagnostic {
    edit_notice(6, &reason.to_string(), None)
}

pub(crate) fn held(
    answer: exact_session_host::selection::Selection,
) -> Result<exact_session_host::selection::Selected, &'static str> {
    use exact_session_host::selection::{Absence, Selection};
    use std::sync::OnceLock;
    static LOANS: [OnceLock<String>; 7] = [const { OnceLock::new() }; 7];
    let (tag, selected) = match answer {
        Selection::Mounted(selected) => (1, Some(selected)),
        Selection::Absent {
            reason: Absence::Unselected,
        } => (2, None),
        Selection::Absent {
            reason: Absence::NotMounted,
        } => (3, None),
        Selection::Absent {
            reason: Absence::Ambiguous,
        } => (4, None),
        Selection::Absent {
            reason: Absence::ForeignPublication,
        } => (5, None),
        Selection::Stale(_) => (6, None),
    };
    let mut out = [0; 96];
    let count = k::ses_edit_held(tag, &mut out).unwrap();
    if count == 0 {
        return Ok(selected.unwrap());
    }
    let bytes = &out[..usize::try_from(count).unwrap()];
    Err(LOANS[tag as usize]
        .get_or_init(|| String::from_utf8(bytes.to_vec()).unwrap())
        .as_str())
}
