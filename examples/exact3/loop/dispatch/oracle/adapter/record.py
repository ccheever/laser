from .install import here,replace

def apply(source,between):
    start=source.index('fn record_run(')
    end=source.index('#[cfg(test)]',start)
    s=source[start:end]
    s=between(s,'    let ran:','    if subset.is_none() {','''    let (covered, tags)=lo_port::associate(units,&commands,selection_tier,subset.is_some());
    let (provisional_apple_traces,untraced)=apple_trace::coverage(root,units,|unit| {
        // The sibling iterator lends elements of this exact slice.
        let index=(std::ptr::from_ref(unit).addr()-units.units.as_ptr().addr())/std::mem::size_of_val(unit);
        covered[index]!=0
    })?;
''')
    s=between(s,'        if let Some((end, _))','    let makespan_seconds', '''        let end=lo_port::binding::ffi::lo_dispatch_log_end(log.as_bytes()).unwrap();
        log.truncate(end as usize);
    }
''')
    s=between(s,'    let awaited_rows:', '    let mut record = Record {','''    let (out,pending,reds,publishers)=lo_port::totals(&commands,&tags,interrupted,subset.is_some());
    let awaited_rows=reds.into_iter().map(|i|AwaitedRow{
        command:commands[i as usize].command.clone(),
        awaited:units.units[tags[i as usize*3] as usize].awaited.clone().unwrap(),
    }).collect();
    let refused_by_publisher=publishers.chunks_exact(2).map(|row|
        (commands[row[0] as usize].refused_by.clone().unwrap(),row[1] as usize)).collect();
''')
    s=between(s,'        dispatch_work: commands.iter()', '        workers,','        dispatch_work: lo_port::charges(&commands),\n')
    s=between(s,'        processor_seconds:', '        load_before,','''        processor_seconds:f64::from_bits(out[10]),
        quiet_seconds:f64::from_bits(out[11]),
''')
    s=between(s,'        status: match', '        awaited: awaited_rows,','''        status:["complete","subset","interrupted"][out[1] as usize].into(),
        subset,
        not_started:pending.into_iter().map(|i|commands[i as usize].command.clone()).collect(),
        passed:out[0]!=0,
        passed_count:out[2] as usize,
        failed_count:out[3] as usize,
        skipped_count:out[4] as usize,
        refused_count:out[5] as usize,
        refused_by_publisher,
        awaited_count:out[7] as usize,
''')
    s=between(s,'    let timed_out =','    eprintln!("{label}: {} passed', '    let timed_out=out[9];\n')
    source=source[:start]+s+source[end:]
    # unit_for has a lifetime parameter, so use its exact original expression.
    old='units.units.iter().filter(|u| command.units.contains(&u.id)).max_by_key(|u| u.gate())'
    assert source.count(old)==1
    return source.replace(old,'''let (_,tags)=lo_port::associate(units,std::slice::from_ref(command),Tier::All,true);
    units.units.get(tags[2] as usize)''')
