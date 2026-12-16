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

#[derive(Default)]
pub(super) struct HookOutput {
    writes: Vec<(super::SlotsId, super::Value)>,
    journal: Vec<String>,
}

pub(super) fn action_output<const DATA: bool>(
    scope: super::Image<'_, DATA>, extras: HookOutput,
) -> Result<super::ActionIntents, super::ActionError> {
    use super::Demand::*;
    let tags = [Observe, More, Retry, MoreOrRetry, Refresh];
    let demands = demand_rows(scope.demands);
    let slots: Vec<_> = scope.writes.iter().map(|(slot, _)| slot.0).collect();
    let sends: Vec<_> = scope.sends.iter().map(|send| send.index as u64).collect();
    let extra: Vec<_> = extras.writes.iter().map(|(slot, _)| slot.0).collect();
    let n = extra.len() + extras.journal.len() + slots.len() + scope.journal.len() + demands.len()/2 + sends.len() + scope.commands.len();
    let mut dst = vec![0; 2 + 2*n];
    #[cfg(test)]
    if std::env::var("CP_OUTPUT_FAULT").as_deref() == Ok("skip") {
        return Ok(super::ActionIntents::default());
    }
    let status = native::ffi::cp_session_write_action(
        &slots, scope.journal.len().try_into().unwrap(), &demands, &sends,
        scope.commands.len().try_into().unwrap(), scope.did_reset,
        &extra, extras.journal.len().try_into().unwrap(), &mut dst,
    ).unwrap();
    match status {
        0 => (),
        6 => return Err(super::ActionError::Core(super::CoreVerdict::ResourceExhausted)),
        code => panic!("action output {code}"),
    }
    let mut writes: Vec<_> = scope.writes.into_iter().map(|(_, v)| Some(v)).collect();
    let mut journal: Vec<_> = scope.journal.into_iter().map(Some).collect();
    let mut added: Vec<_> = extras.writes.into_iter().map(|(_, v)| Some(v)).collect();
    let mut notes: Vec<_> = extras.journal.into_iter().map(Some).collect();
    let mut calls: Vec<_> = scope.sends.into_iter().map(Some).collect();
    let mut commands: Vec<_> = scope.commands.into_iter().map(Some).collect();
    let mut result = super::ActionIntents {did_reset: dst[0]!=0, ..Default::default()};
    #[cfg(test)]
    if std::env::var("CP_OUTPUT_FAULT").as_deref() == Ok("reply") {
        dst[1] = dst[1].saturating_sub(1);
    }
    if !extra.is_empty() {
        if std::env::var("CP_MIXED_FAULT").as_deref() == Ok("reply") {
            dst[1] = dst[1].saturating_sub(1);
        }
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K marked batch {:?}", &dst[..2+2*dst[1] as usize]);
        }
    }
    let used = 2 + 2 * dst[1] as usize;
    for pair in dst[2..used].chunks_exact(2) {
        let payload = pair[0] as u32 as usize;
        match pair[0] >> 32 {
            0 => result.writes.push((super::SlotsId(pair[1] as u32), writes[payload-1].take().unwrap())),
            1 => result.journal.push(journal[payload-1].take().unwrap()),
            2 => { result.demands.insert(pair[1] as usize, tags[payload]); }
            3 => {
                let mut send = calls[payload-1].take().unwrap();
                send.index = pair[1] as usize;
                result.sends.push(send);
            }
            4 => result.commands.push(commands[payload-1].take().unwrap()),
            6 => result.writes.push((super::SlotsId(pair[1] as u32), added[payload-1].take().unwrap())),
            7 => result.journal.push(notes[payload-1].take().unwrap()),
            tag => panic!("action intent {tag}"),
        }
    }
    Ok(result)
}
