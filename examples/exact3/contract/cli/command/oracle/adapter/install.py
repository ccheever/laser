"""Install only on a disposable copy made by the CLI group's stock driver."""
from pathlib import Path
import shutil

work = Path.cwd()
tree = work/'tree'
assert (tree/'.cli-scratch-copy').is_file()
src = tree/'contract/cli/src'
here = Path(__file__).resolve().parent
modules = ['options', 'verify', 'ts', 'dispatch', 'usage', 'build_flow']


def replace(file, first, after, code):
    path = src/file
    text = path.read_text()
    left = text.index(first)
    right = text.index(after,left)
    path.write_text(text[:left]+code+'\n'+text[right:])


replace('build.rs','fn options(', 'fn parent(', (here/'options.rs').read_text())
with (src/'main.rs').open('a') as main:
    for mod in modules:
        shutil.copy(work/f'abi/{mod}.rs',src/f'k_{mod}.rs')
        main.write(f'\nmod k_{mod};\n#[link(name="{mod}", kind="static")]\nunsafe extern "C" {{}}\n')
replace('verify.rs','pub fn run(', '#[cfg(test)]', (here/'verify.rs').read_text())
replace('build/ts.rs','const IBC_MAGIC:', 'pub(super) struct BuiltTs', '')
replace('build/ts.rs','fn decode_hex(', 'fn driver(', '')
replace('build/ts.rs','    let mut parts = parts.into_iter();','    Ok(BuiltTs {', (here/'ts.rs').read_text())

# Keep the existing per-command producers. Remove Rust's dispatch,
# top-level help and stream policy in the experimental binary.
main = (src/'main.rs').read_text()
jobs = main[main.index('        Some("build") =>'):main.index('        _ => {\n            eprintln!("{}", usage());')]
verbs = 'build check preflight migrate symbols sources fmt test lean verify vocab previews why gallery forma types rust'
for i,verb in enumerate(verbs.split(),1):
    old=f'Some("{verb}") =>'
    assert old in jobs
    jobs=jobs.replace(old, f'{i} =>')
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
