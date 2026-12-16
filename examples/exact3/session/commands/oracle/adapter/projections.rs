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
    let mut rows = [k::SesCliFinding::default(); 5];
    let mut dst = vec![0; 1024];
    let count = loop {
        let n = k::ses_cli_losses(left.store_close.is_some(),left.unsaved as u64,left.refused as u64,
            left.unconfirmed as u64,left.within_ms,left.unstored_replies as u64,
            left.store_close.as_deref().unwrap_or("").as_bytes(),&mut rows,&mut dst).unwrap();
        match n {
            -1 if dst.len() < u32::MAX as usize => dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize),0),
            0.. => break n as usize,
            _ => panic!("invalid diagnostic projection {n}"),
        }
    };
    let text = |a:u32,b:u32| std::str::from_utf8(&dst[a as usize..b as usize]).unwrap();
    rows[..count].iter().map(|row|{
        let msg = text(row.start,row.middle);
        let finding = if row.warning==0 {
            explained(ids::SESSION_REFUSED,msg)
        } else {
            let mut d=Diagnostic::new(ids::SESSION_REFUSED,msg);
            d.severity=exact_diag::Severity::Warning;
            d
        };
        finding.lost(text(row.middle,row.end))
    }).collect()
}

fn handle_line(h:&crate::api::WorkHandle,listed:bool) -> String {
    render(|dst|k::ses_cli_handles(h.handle.as_bytes(),h.kind.as_bytes(),h.host.as_bytes(),
        h.state.as_bytes(),h.stage.as_bytes(),listed,h.stage_elapsed_ms,dst))
}

fn detail(tag: u32, name: &str, message: &str) -> String {
    render(|dst| k::ses_cli_detail(tag, name.as_bytes(), message.as_bytes(), dst))
}

fn answering(ticket: u64, action: u32) -> String {
    render(|dst| k::ses_cli_answering(ticket, action, dst))
}
