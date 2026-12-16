from pathlib import Path

folder=Path(__file__).parent


def queue(change,block):
    change('HashSet, VecDeque','HashSet')
    change('let mut selected: Vec<&Unit>', 'let selected: Vec<&Unit>')
    change('selected.sort_by_key(|u| (u.price(), &u.id));','let mut pending_rows=lo_order(&selected);')
    change('let mut outcomes = BTreeMap::<String, Result<(), (String, String)>>::new();',
           'let mut failure_rows: Vec<Option<(String,String)>>=vec![None;selected.len()];')
    block('    let mut initial = selected.into_iter()', '        if changed || stopped', '''    while lo_pending(&mut pending_rows,1,0)==1 {
        let unit=selected[pending_rows[4] as usize-1];
        let confirmation=pending_rows[5].checked_sub(1).map(|i|i as usize);
''')
    block('        if let Some(outcome) = outcomes.get(&command)', '        if verdict.cost.units_run == 0',
          (folder/'lookup.rs').read_text())
    change('outcomes.insert(command.clone(), Err((step.clone(), reason.clone())));',
           '''assert_eq!(lo_pending(&mut pending_rows,3,0),1);
            failure_rows[pending_rows[4] as usize-1]=Some((step.clone(),reason.clone()));''')
    block('            awaiting.insert(command, miss);', '                report.diagnostics.push(PROCESSOR_LOAD', '''            assert_eq!(lo_pending(&mut pending_rows,4,miss),4);
            if pending_rows[3]==4 {
''')
    change('outcomes.insert(command, Ok(()));','assert_eq!(lo_pending(&mut pending_rows,5,0),1);')
    change('awaiting.len() as u64','pending_rows[3]')
