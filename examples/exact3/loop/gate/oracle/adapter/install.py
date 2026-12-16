"""Replace only gate.rs bodies in a disposable copy. Never edit a Rust test."""
from pathlib import Path
from adapter.order import queue

folder = Path(__file__).parent


def apply(mod):
    s = mod.read_text()

    def change(old, new):
        nonlocal s
        assert s.count(old)==1,old
        s = s.replace(old,new)

    def block(start, end, replacement):
        left = s.index(start)
        right = s.index(end,left)
        change(s[left:right],replacement)

    def body(name, code, indent=''):
        left = s.index('fn '+name+'(')
        start = s.index('{',left)+1
        right = s.index('\n'+indent+'}',start)
        change(s[start:right],'\n'+indent+'    '+code)

    body('stale_declaration','lo_abi::lo_gate_stale(self.unit.as_bytes(), self.observed_ms, self.measured_ms).unwrap()', '    ')
    body('discovery_allowance','Duration::from_nanos(lo_abi::lo_gate_discovery(budget.as_secs(),budget.subsec_nanos()).unwrap())')
    body('relative_diagnostic','lo_string(|buf| lo_abi::lo_gate_relative(text.as_bytes(),buf).unwrap()).unwrap()')
    block('        let paths = regex::Regex::new(', '        let mut value = serde_json::to_value', '        let paths = ();\n')
    s=s.replace('paths: &regex::Regex', 'paths: &()')
    s=s.replace('fn relative_diagnostic(text: &str, paths:', 'fn relative_diagnostic(text: &str, _paths:')
    body('private_index',(folder/'index.rs').read_text())
    block('fn lock_until(', '/// Cargo preparation', '')
    body('deps_files_with',(folder/'deps.rs').read_text())
    body('build_command','lo_build(check)')
    body('prepare_part_only_builds','lo_abi::lo_gate_prepare(part.as_bytes()).unwrap()')
    body('text','lo_text(unit)')
    change('failure.reason.starts_with("interrupted:")','lo_abi::lo_gate_interrupted(failure.reason.as_bytes()).unwrap()')
    block('        let cancelled =','        if let Err(error) =', '''        let save = lo_abi::lo_gate_save(dry, matches!(invocation, Invocation::Integration { .. }), report.interruption().is_some()).unwrap();
''')
    change('if dry || cancelled','if !save')
    change('n.starts_with("gate-") && n.ends_with(".json")','lo_abi::lo_gate_keep(n.as_bytes()).unwrap()')
    change('let mut records = Vec::new();','''use std::os::unix::fs::MetadataExt;
    let mut paths = Vec::new();
    let mut files = Vec::new();
    let mut bytes = Vec::new();''')
    change('records.push((entry.metadata()?.modified()?, entry.path()));','''let meta=entry.metadata()?;
            let span=lo_span(&mut bytes,name.to_str().unwrap());
            files.extend([meta.mtime() as u64,meta.mtime_nsec() as u64,span]);
            paths.push(entry.path());''')
    block('    records.sort_unstable();','    file.persist_noclobber', '''    for i in lo_removals(&bytes,&files) {
        fs::remove_file(&paths[i as usize])?;
    }
''')
    block('            let reported: HashSet<_>', '            verdict.not_started.extend(unreported);', '''            let selected:Vec<_>=selection.gate.into_iter()
                .chain(selection.hourly.into_iter().map(|(i,_)| i))
                .map(|i| &units.units[i]).collect();
            let unreported=lo_unreported(verdict,&selected).into_iter().map(|i|
                finding(selected[i as usize],format!("gate stopped before recording this unit: {reason}")));
''')
    s+='\n'+(folder/'ledger.rs').read_text()
    change('    const LIMIT: usize = 8;\n','')
    block('        let kinds =','            let seconds = discovery_allowance', '''        let class = lo_abi::lo_gate_reason(f.unit.as_bytes(), f.reason.as_bytes(), discovering).unwrap();
        if class == 1 {
            f.unit = "machine".into();
        } else if class == 2 {
''')
    block('        } else if !f.reason.starts_with(crate::TABLE_SCHEMA)','            f.reason = format!', '''        } else if class == 3 {
''')
    block('    let admitted =','    report\n}', '''    verdict.passed = lo_abi::lo_gate_passed(
        !verdict.failures.is_empty(), verdict.not_run.is_some(),
        matches!(invocation, Invocation::Integration { .. }),
        matches!(invocation, Invocation::Integration { admission: true, .. }),
        matches!(invocation, Invocation::Integration { refused: Some(_), .. }),
        verdict.checks.as_ref().is_some_and(|c| c.unchecked.is_empty())).unwrap();
''')
    block('            *charged +=','            Ok(output)',(folder/'charge.rs').read_text())
    block('        let over_wall =','            deps_files(&units.build, usize::MAX', '''        let budget_ms = unit.budget_ms.unwrap();
        let decision = lo_abi::lo_gate_judge(unit_ms,unit_wall_ms,budget_ms,unit.price(),over,
            confirmation.is_some(),output.timed_out,build_stop.is_some(),output.success).unwrap();
        let class = decision & 255;
        let files = if decision & 256 != 0 {
''')
    change('capture, shell, tail, Output','capture, shell, Output')
    block('        let mut failure = if over_wall','        } else if unit_ms > budget_ms',
          (folder/'message.rs').read_text())
    block('        let failure = failure.map','        if let Some(reason) = &failure','')
    change('unit_ms > budget_ms || unit_ms > unit.price().saturating_mul(3) || over','decision & 512 != 0')
    change('if over && failure.is_none()','if decision & 1024 != 0')
    change('retained_count > 3 && awaiting.len() <= 3','lo_abi::lo_gate_load(retained_count as u64, awaiting.len() as u64).unwrap()')
    block('    if matches!(invocation, Invocation::Qualification)','        let saved = remember_qualification', '''    if lo_abi::lo_gate_qualify(matches!(invocation, Invocation::Qualification), changed,
        stopped.is_some(), before.working == report.index, !verdict.failures.is_empty(),
        verdict.budget_misses.iter().any(|m| m.confirmation.is_some())).unwrap() {
''')
    block('                (receipt.completed_tests','                    return Err(format!(\n                        "{receipt_path', '''                lo_abi::lo_gate_receipt(receipt.completed_tests,
                    crate::hourly::artifacts::needs_test_evidence(&unit.check),
                    options.remeasure.as_ref().is_some_and(|r| r == "all" || unit.id == *r ||
                        units.command_packages(unit).contains(r.as_str())),receipt.key == key.hash).unwrap() != 0
            }) {
                if receipt.key != key.hash {
''')
    queue(change,block)
    s+='\n'+(folder/'pending.rs').read_text()
    mod.write_text(s+'\n'+(folder/'commands.rs').read_text())
