"""Put the original outcome loop and the actual K adapter side by side."""
from pathlib import Path

def source(reference):
    start=reference.index('    let mut failures = Vec::new();',reference.index('pub fn refresh_apple_trace'))
    stop=reference.index('    if failures.is_empty()',start)
    report=reference[reference.index('    Ok(json!({',stop)+7:].split('))\n}')[0]+');'
    report=report.replace('start.elapsed().as_secs_f64()', 'elapsed')
    trials=Path('oracle/dispatch.rs').read_text().replace('// ORIGINAL_OUTCOMES',reference[start:stop]).replace('// ORIGINAL_REPORT',report)
    host=Path('oracle/adapter/host.rs').read_text()
    output=host[host.index('#[derive(Default)]\nstruct Output'):host.index('pub fn refresh_apple_trace')]
    output=output.replace('struct Output {','struct Output {\n    input:Value,')
    output=output.replace('let (words, text) = (&obs.0, &obs.1);','''let captured=decode(&serde_json::to_vec(&[obs]).unwrap()).unwrap();
                let (words,text)=(captured.words,captured.text);''')
    output=output.replace('self.text = table.text;', '''self.input=json!([table.words,table.count,dispatch,labels,String::from_utf8(table.text.clone()).unwrap()]);
        self.text = table.text;''')
    helpers=Path('oracle/adapter/trace.rs').read_text()
    return ('\nmod k {include!(env!("TRACE_BINDINGS"));}\n'+helpers[helpers.index('#[derive(Default, Debug)]'):helpers.index('impl Table {')]+output+trials)
