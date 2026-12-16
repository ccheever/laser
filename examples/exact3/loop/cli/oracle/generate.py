"""Observe execute just before dispatch. Its operation bodies never run in the fuzzer."""
import os,re,shutil,json
from pathlib import Path

def project(main):
    s=main[:main.index('    match operation.as_str() {')]
    s=s.replace("let margin = match","let margin: Option<u64> = match")
    s=s.replace('fn execute()', 'fn stock(args: &[String])').replace('std::env::args().skip(1)','args.iter().cloned()')
    for target,answer in [('defects::run','[10,args.collect::<Vec<_>>()]'),
        ('lockfiles::check','[9]'),('hourly::refresh_apple_trace','[11,args.collect::<Vec<_>>()]'),
        ('measure::selections','[7,margin]'),('measure::measure','[8,ids,args.iter().any(|a| a=="--check")]')]:
        start=s.index('return exact_loop::'+target)
        end=s.index(';',start)
        s=s[:start]+'return Ok(json!('+answer+'))'+s[end:]
    # Project on a fixed host. Suppress both filesystem and environment lookups.
    s=s.replace('let current = std::env::current_dir().map_err(|e| e.to_string())?;', 'let current = PathBuf::from("/cwd");')
    s=s[:s.index('cache: std::env')]+'cache: PathBuf::from("cache"),\n        '+s[s.index('build_budget: Duration'):]
    s=s.replace('deny: default_deny()', 'deny: None').replace('std::fs::read_to_string(value).map_err(|e| e.to_string())?', 'format!("file:{value}")')
    return s+'''
    let kind=match operation.as_str() {
        "gate"=>1,"check"=>2,"queue" if admission=>5,"queue" if dry=>3,
        "queue"=>4,"hourly"=>6,_=>return Err(USAGE.into())
    };
    let flag=options.all||summary||(dry&&message.is_none());
    Ok(json!([kind,options.root,options.cache,options.deny,options.base,range,options.remeasure,
        branch,owner,owner_override,message,options.budget.as_millis(),options.build_budget.as_millis(),
        flag,pruning as u32,tier as u32,only]))
}
'''

def generate(run,overlay,folder):
    dest=overlay('generate')
    src=dest/'loop/examples'
    src.mkdir(exist_ok=True)
    main=(dest/'loop/src/main.rs').read_text()
    import diagnostics
    from wasm import test_source
    # The priority code is confined to the test module, as in Rust.
    module=dest/'loop/src/hourly.rs'
    fixture=(dest/'loop/src/tests/hourly_measure.rs').read_text()
    helper=fixture[fixture.index('fn previous_seconds('):fixture.index('#[test]',fixture.index('fn previous_seconds('))]
    module.write_text(module.read_text()+'\npub mod cli_prior;\n')
    (dest/'loop/src/hourly/cli_prior.rs').write_text(Path('oracle/history_driver.rs').read_text()+helper)
    probe=folder/'with-history'
    probe.mkdir()
    for name in ('base.lsrk','types.lsrk','unit_catalog.lsrk'): shutil.copy(folder/name,probe)
    (probe/'cli.lsrk').write_text(test_source((folder/'cli.lsrk').read_text())+Path('oracle/historical.lsrk').read_text())
    run([os.environ['LASER'],'build','cli.lsrk','--release','--lean','--static-lib','libcli.a','--emit-abi','abi'],probe)
    folder=probe
    (src/'generate.rs').write_text(project(main)+Path('oracle/adapter/paths.rs').read_text()+Path('oracle/generate.rs').read_text()+measurements(dest)+Path('oracle/render.rs').read_text()+diagnostics.source(main)+Path('oracle/history_cases.rs').read_text())
    shutil.copy(folder/'abi/cli.rs',src)
    cmd=['cargo','rustc','--release','--offline','--locked','-p','exact-loop','--example','generate','--message-format=json','--','-L',str(folder),'-lstatic=cli']
    log=run(cmd,dest,CARGO_TARGET_DIR=str(dest.parent/'release-build'))
    binary,=[m['executable'] for m in (json.loads(l) for l in log.splitlines() if l.startswith('{'))
        if m.get('target',{}).get('name')=='generate' and m.get('executable')]
    data=run([binary])
    fixed,measurement,traces,responses,stats=data.strip().split('\n')
    return fixed,measurement,traces,responses,json.loads(stats)

def measurements(dest):
    path=dest/'loop/src'
    measure=(path/'measure.rs').read_text()
    process=(path/'process.rs').read_text()
    units=(path/'units.rs').read_text()
    def item(text,marker):
        start=text.index(marker)
        end=text.index('\n}',start)
        return text[start:end+2]
    start=measure.index('            let at = row.id')
    end=measure.index('            measurements.push',start)
    editor=measure[start:end]
    editor=editor[:editor.index('            let raw')] + editor[editor.index('            let mut table'):]
    operation=(dest/'loop/tests/operation.rs').read_text()
    declaration=re.search(r'let text = (".*?");',operation)[1]
    return '\n'.join([
        item(process,'#[derive(Clone, Default)]\npub(crate) struct Output'),
        item(measure,'pub(crate) fn format_drift'),item(units,'pub(crate) fn file_unit'),
        'const FIELDS:'+measure.split('const FIELDS:')[1].split(';\\n')[0].split('\n')[0],
        'const FIXTURE:&str='+declaration+';',
        'struct Named { id: String }',
        'fn stock_edit(raw:&str,file:&str,row:Named,readings_ms:[u64;5])->Result<(String,u64,u64),String>{',
        'let mut doc=raw.parse::<toml_edit::DocumentMut>().map_err(|e|e.to_string())?;',
        measure[measure.index('        let measured_ms ='):measure.index('        if unit.source.is_none()',measure.index('        let measured_ms ='))],
        editor,'Ok((doc.to_string(),measured_ms,budget_ms))\n}',
        Path('oracle/measurements.rs').read_text(),trace(measure)])

def trace(measure):
    # Preserve the Rust lookup, deduplication, receiver, iteration and
    # write conditions. Replace only the actual effects by trace entries.
    body=measure[measure.index('    ids.first()'):measure.index('    Ok(\n        serde_json::json!({"passed"')]
    def splice(a,b,lines):
        nonlocal body
        body=body[:body.index(a)]+lines+'\n'+body[body.index(b,body.index(a)):]
    splice('    let units = Units::load_measuring','    let mut done', '''
    let mut files=std::collections::BTreeMap::new();
    let mut failures=Vec::new();
    actions.push(json!([20]));
''')
    body=body.replace('&&Unit','&&TraceUnit')
    splice('        let mut loads','        for _ in 0..5','')
    splice('            loads.push','        let measured_ms =','''
            actions.push(json!([21]));
            let ms=[0u64,50,51,75,100][readings_ms.len()];
            let pos=units.units.iter().position(|x|std::ptr::eq(x,reader)).unwrap();
            actions.push(json!([22,pos,ms]));
            readings_ms.push(ms);
            if fail {failures.push(true);}
        }''')
    splice('            measurements.push','            continue;', '''
            actions.push(json!([23,unit.id,readings_ms,measured_ms,budget_ms]));''')
    splice('            let at = row.id','    if failures.is_empty()', '''
            files.insert(file,());
            actions.push(json!([24,row.id,readings_ms,measured_ms,budget_ms]));
        }
    }''')
    body=body[:body.index('            std::fs::write')]+'''
            actions.push(json!([25,file]));
        }
    }
    Ok(())
}'''
    return '\n'+Path('oracle/trace.rs').read_text()+'''
fn sample_trace(units:&Catalog,ids:&[String],check:bool,fail:bool,actions:&mut Vec<Value>)->Result<(),String>{
'''+body

def historical(tree):
    # The test stays untouched. Lift the fixture and both answers
    # asserted in the unmodified (stock and overlay) test.
    s=(tree/'loop/src/tests/hourly_measure.rs').read_text().split('fn historical_dispatcher_priority')[1].split('fn previous(')[0]
    records=re.search('let records = r#"(.*?)"#;',s,re.S)[1]
    cmd=re.search(r'command: "([^"]*)"',s)[1]
    prep=re.search(r'build_prepare = Some\("([^"]*)"',s)[1]
    ms=int(re.search(r'measured_ms = Some\((\d+)',s)[1])
    expected=[float(v) for v in re.findall(r'previous_seconds\(.*?, ([\d.]+)\);',s)]
    assert len(expected)==2 and 'unit.build_prepare = None' in s
    return json.dumps([records,cmd,prep,ms,expected],separators=(',',':'))
