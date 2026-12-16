"""Install only on a disposable copy made by the CLI group's stock driver."""
from pathlib import Path
import shutil

work = Path.cwd()
tree = work/'tree'
assert (tree/'.cli-scratch-copy').is_file()
src = tree/'contract/cli/src'
here = Path(__file__).resolve().parent
modules = ['verify', 'ts', 'ts_path', 'ts_request', 'ts_reply', 'dispatch', 'usage', 'build_flow']


def replace(file, first, after, code):
    path = src/file
    text = path.read_text()
    left = text.index(first)
    right = text.index(after,left)
    path.write_text(text[:left]+code+'\n'+text[right:])


from workflow import workflow
workflow(src)
with (src/'main.rs').open('a') as main:
    for mod in modules:
        shutil.copy(work/f'abi/{mod}.rs',src/f'k_{mod}.rs')
        main.write(f'\nmod k_{mod};\n#[link(name="{mod}", kind="static")]\nunsafe extern "C" {{}}\n')
replace('verify.rs','pub(crate) const USAGE:', '#[cfg(test)]', (here/'verify.rs').read_text())
replace('build/ts.rs','const IBC_MAGIC:', 'pub(super) struct BuiltTs', '')
replace('build/ts.rs','fn decode_hex(', 'pub(super) fn build(', (here/'driver.rs').read_text())
replace('build/ts.rs','    let request = json!', '    let mut child', (here/'request.rs').read_text())
replace('build/ts.rs','    contract::publish_plan(', '\n}', (here/'publish.rs').read_text())
replace('build/ts.rs','use serde_json::{json, Value};','use std::io::Write;', 'use serde_json::Value;')
ts=(src/'build/ts.rs').read_text()
start='    let response: Result<Vec<String>, Value>'
diagnostic=ts[ts.index(start):ts.index('    let mut parts = parts.into_iter();')]
diagnostic=diagnostic.replace('let parts = response.map_err','let _ = response.map_err')
replace('build/ts.rs',start,'    Ok(BuiltTs {', (here/'ts.rs').read_text().replace('DRIVER_ERROR',diagnostic))

# Keep producer calls. Each successful handler takes the selected operands.
main = (src/'main.rs').read_text()
jobs = main[main.index('        Some("build") =>'):main.index('        _ => {\n            eprintln!("{}", usage());')]
verbs = 'build check preflight migrate symbols sources fmt test lean verify vocab previews why gallery forma types rust'
for i,verb in enumerate(verbs.split(),1):
    old=f'Some("{verb}") =>'
    assert old in jobs
    jobs=jobs.replace(old, f'{i} =>')
from handlers import install
jobs=install(src, jobs)
jobs=jobs.replace('build::preflight(&args[1..])','build::preflight(get(0).unwrap(),flags&1!=0,get(7))')
jobs=jobs.replace('build::run(&args[1..])','build::run(tail,&job)')
replace('main.rs','    match args.first().map(String::as_str) {','\n}\n',
        (here/'dispatch.rs').read_text()+jobs+'        _ => unreachable!(),\n    }')
replace('main.rs','fn usage() -> String {','#[cfg(windows)]','')
replace('main.rs','    if let Err(error) = result {','\n}\n', '''
    let status = match &result {
        Ok(()) => 0,
        Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => 1,
        Err(_) => 2,
    };
    let exit = k_usage::cli_command_stdout(status).unwrap();
    if exit >= 0 {
        if exit != 0 { eprintln!("contract: stdout: {}",result.unwrap_err()); }
        std::process::exit(exit);
    }''')
replace('build.rs','        let all: Vec<String> = errors.iter().chain(warnings)', '    } else {',
        (here/'report.rs').read_text())
