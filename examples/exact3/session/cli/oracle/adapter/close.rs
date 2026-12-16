use exact_diag::{Action, Applicability, Class, Diagnostic, Fix, Severity};
use exact_session::api;

fn project(fields: &[u32], bytes: &[u8], at: &mut usize) -> Diagnostic {
    let mut read = |end: u32| {
        let start = *at;
        *at = end as usize;
        &bytes[start..*at]
    };
    let text = |b: &[u8]| std::str::from_utf8(b).unwrap().to_owned();
    let id = text(read(fields[3]));
    let message = text(read(fields[4]));
    let lost = Some(text(read(fields[5])));
    let doc = text(read(fields[6]));
    let title = text(read(fields[7]));
    let mut args = read(fields[8]);
    let mut fixes = Vec::new();
    if !title.is_empty() || !args.is_empty() {
        let mut argv = Vec::new();
        while !args.is_empty() {
            let n = u32::from_le_bytes(args[..4].try_into().unwrap()) as usize;
            argv.push(text(&args[4..4 + n]));
            args = &args[4 + n..];
        }
        let applicability = match fields[2] {
            1 => Applicability::MachineApplicable,
            2 => Applicability::PossiblyWrong,
            3 => Applicability::None,
            _ => panic!("bad applicability"),
        };
        fixes.push(Fix {
            title,
            applicability,
            action: Action::Command { argv },
        });
    }
    let mut expected = None;
    let mut actual = None;
    let mut host_fact = None;
    if fields.len() == 14 {
        let flags = fields[13];
        let e = read(fields[9]);
        let a = read(fields[10]);
        let host = read(fields[11]);
        let fact = read(fields[12]);
        if flags & 1 != 0 {
            expected = Some(text(e));
        }
        if flags & 2 != 0 {
            actual = Some(text(a));
        }
        if flags & 4 != 0 {
            host_fact = Some(exact_diag::HostFact {
                host: text(host),
                fact: text(fact),
            });
        }
    }
    Diagnostic {
        id,
        message,
        lost,
        doc,
        fixes,
        class: match fields[0] {
            1 => Class::Finding,
            2 => Class::Usage,
            3 => Class::Environment,
            4 => Class::Internal,
            _ => panic!("bad class"),
        },
        severity: match fields[1] {
            1 => Severity::Error,
            2 => Severity::Warning,
            _ => panic!("bad severity"),
        },
        range: None,
        expected,
        actual,
        related: vec![],
        host_fact,
        consequences: vec![],
    }
}

pub fn not_saved(left: &api::Ended) -> Vec<Diagnostic> {
    let why = left.store_close.as_deref().unwrap_or("").as_bytes();
    let mut bytes = vec![0; 2048 + why.len()];
    let mut rows = [0; 45];
    let packed = crate::k::ses_cli_not_saved(
        left.unsaved as u64,
        left.refused as u64,
        left.unconfirmed as u64,
        left.within_ms,
        left.unstored_replies as u64,
        left.store_close.is_some(),
        why,
        &mut rows,
        &mut bytes,
    )
    .unwrap();
    assert!(packed >= 0);
    let mut end = 0;
    let out = rows[..(packed >> 32) as usize * 9]
        .chunks_exact(9)
        .map(|r| project(r, &bytes, &mut end))
        .collect();
    assert_eq!(end, packed as u32 as usize);
    out
}

pub fn summary(left: &api::Ended) -> String {
    let mut text = [0; 512];
    let n = crate::k::ses_cli_edits_not_saved(
        left.unsaved as u64,
        left.refused as u64,
        left.unconfirmed as u64,
        left.within_ms,
        &mut text,
    )
    .unwrap();
    String::from_utf8(text[..usize::try_from(n).unwrap()].to_vec()).unwrap()
}

pub fn refused(kind: u32, number: u64, detail: &str, host: Option<&str>) -> Diagnostic {
    let name = host.unwrap_or("").as_bytes();
    let mut storage = vec![0; 1024 + detail.len() + name.len()];
    let mut words = [0; 14];
    let size = crate::k::ses_cli_refused(
        kind,
        number,
        detail.as_bytes(),
        host.is_some(),
        name,
        &mut words,
        &mut storage,
    )
    .unwrap();
    assert!(size > 0);
    let mut end = 0;
    let answer = project(&words, &storage, &mut end);
    assert_eq!(end, size as usize);
    answer
}
