// Loan plan values and journal lines for one invocation. K returns
// the accepted slots and their one-based payload references.
fn local_writer(
    producer: u32,
    keys: &[u64],
    lines: usize,
) -> Result<Vec<u64>, super::ActionError> {
    let mut order = vec![0; if producer == 2 { keys.len() } else { 0 }];
    let mut result = vec![0; 1 + 2 * (keys.len() + lines)];
    #[cfg(test)]
    if producer == 3 && std::env::var("CP_WRITE_FAULT").as_deref() == Ok("skip") {
        return Ok(vec![0]);
    }
    let status = native::ffi::cp_session_write_local(
        producer, lines.try_into().unwrap(), keys, &mut order, &mut result,
    ).unwrap();
    match status {
        0 => (),
        6 => return Err(super::ActionError::Core(super::CoreVerdict::ResourceExhausted)),
        other => panic!("write producer {producer} returned {other}"),
    }
    #[cfg(test)]
    if producer == 3 && std::env::var("CP_WRITE_FAULT").as_deref() == Ok("reply") {
        result[0] = result[0].saturating_sub(1);
    }
    result.truncate(1 + result[0] as usize * 2);
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
        std::eprintln!("K local writer {producer} {lines} {keys:?} {result:?}");
    }
    Ok(result)
}

pub(super) fn write_slots(
    writes: Vec<(super::SlotsId, super::Value)>,
    journal: Vec<String>,
) -> Result<super::ActionIntents, super::ActionError> {
    let keys: Vec<_> = writes.iter().map(|(slot, _)| u64::from(slot.0)).collect();
    let result = local_writer(3, &keys, journal.len())?;
    let mut values: Vec<_> = writes.into_iter().map(|(_, v)| Some(v)).collect();
    let mut lines: Vec<_> = journal.into_iter().map(Some).collect();
    let mut batch = super::ActionIntents::default();
    for (i, row) in result[1..].chunks_exact(2).enumerate() {
        let loan = row[1] as usize - 1;
        if i < keys.len() {
            batch.writes.push((super::SlotsId(row[0].try_into().unwrap()), values[loan].take().unwrap()));
        } else {
            batch.journal.push(lines[loan].take().unwrap());
        }
    }
    Ok(batch)
}

pub(super) fn refresh_rows(resources: &[usize]) -> Result<super::ActionIntents, super::ActionError> {
    use super::Demand::*;
    let tags = [Observe, More, Retry, MoreOrRetry, Refresh];
    let keys: Vec<_> = resources.iter().map(|&r| r as u64).collect();
    let result = local_writer(2, &keys, 0)?;
    let demands = result[1..].chunks_exact(2)
        .map(|pair| (pair[0] as usize, tags[pair[1] as usize]))
        .collect();
    Ok(super::ActionIntents { demands, ..Default::default() })
}
