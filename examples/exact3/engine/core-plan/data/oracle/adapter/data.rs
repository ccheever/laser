fn due_tag(d: crate::Due) -> (u32,u32) {
    match d {
        crate::Due::Then(i) => (0,i as u32),
        crate::Due::Queue(i) => (1,i as u32),
        crate::Due::Timer(i) => (2,i as u32),
        crate::Due::Poll(i) => (3,i as u32),
        crate::Due::LiveTime => (4,0),
    }
}

pub(super) fn sources<const SELECT:u32>(
    state:&mut State, core:&mut CoreSession, pages:usize, mutations:usize,
) -> Result<(),String> {
    let data=state.data.as_ref();
    let values:Vec<_>=data.map(|d|d.resources().stand_ins().into_iter().cloned().collect()).unwrap_or_default();
    let count=data.map_or(0, |d|d.failure_readers().len());
    for ordinal in 0.. {
        let row=ffi::cp_data_sources(data.is_some(), SELECT, values.len() as u32,
            pages as u32,count as u32,mutations as u32,ordinal).unwrap();
        let value=match row as u32 {
            0 => break,
            1 => values[(row>>32) as usize].clone(),
            2 => Value::Bool(false),
            3 => Value::NONE,
            _ => unreachable!(),
        };
        state.graph.source(core,value).map_err(|e| format!("{e:?}"))?;
    }
    Ok(())
}
