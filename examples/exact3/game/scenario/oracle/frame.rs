// Storage-only bridge shared by the reference observer and display adapter.
pub fn frame(report: &exact_game_scenario::Report) -> Vec<u8> {
    fn text(dst: &mut Vec<u8>, value: &str) {
        dst.extend(u32::try_from(value.len()).unwrap().to_le_bytes());
        dst.extend(value.as_bytes());
    }
    let mut dst=Vec::new();
    let summary=report.summary;
    for n in [report.opened_at.0, report.stopped_at.0, report.stopping_save.len() as u64,
              summary.passed as u64, summary.failed as u64, summary.refused as u64,
              summary.unverified as u64] {
        dst.extend(n.to_le_bytes());
    }
    let reason=report.outcome().refusal();
    dst.push(reason.is_some() as u8);
    text(&mut dst,report.name());
    text(&mut dst,reason.unwrap_or(""));
    dst.extend(u32::try_from(report.lines.len()).unwrap().to_le_bytes());
    for line in &report.lines {
        dst.push(line.status as u8);
        dst.extend((line.position as u64).to_le_bytes());
        text(&mut dst,&line.text);
        text(&mut dst,&line.seen);
    }
    for detail in &report.refusal_details { text(&mut dst,detail); }
    dst
}
