fn render(mut write: impl FnMut(&mut [u8]) -> Result<i64, k::LaserError>) -> String {
    let mut dst = vec![0;128];
    loop {
        match write(&mut dst).unwrap() {
            -1 if dst.len() < u32::MAX as usize => dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize),0),
            n if n>=0 => {
                dst.truncate(n as usize);
                return String::from_utf8(dst).unwrap()
            }
            n => panic!("invalid command projection {n}"),
        }
    }
}

fn message(tag:u32,name:&str) -> String {
    render(|dst| k::ses_cli_error(tag,name.as_bytes(),dst))
}

pub(crate) fn not_saved(left:&api::Ended) -> Vec<Diagnostic> {
    let mut findings=Vec::new();
    for index in 0..5 {
        let field=|loss|render(|dst|k::ses_cli_not_saved(index,loss,left.store_close.is_some(),
            left.unsaved as u64,left.refused as u64,left.unconfirmed as u64,left.within_ms,
            left.unstored_replies as u64,left.store_close.as_deref().unwrap_or("").as_bytes(),dst));
        let text=field(false);
        if text.is_empty(){continue}
        let mut d=Diagnostic::new(ids::SESSION_REFUSED,text).lost(field(true));
        if index>=3 {
            d.severity=exact_diag::Severity::Warning;
        }else{
            let id=ids::SESSION_REFUSED.name;
            d=d.fix(Fix::command(format!("Read the rule for {id}"),Applicability::None,["exact","explain",id]));
        }
        findings.push(d)
    }
    findings
}

fn handle_line(h:&crate::api::WorkHandle,listed:bool) -> String {
    render(|dst|k::ses_cli_handles(h.handle.as_bytes(),h.kind.as_bytes(),h.host.as_bytes(),
        h.state.as_bytes(),h.stage.as_bytes(),listed,h.stage_elapsed_ms,dst))
}
