"""Build the Rust reference for shared/shell_steps.lsrk.

Copies Step, assignment, SEPARATORS and steps unchanged out of the pinned
loop/src/hourly/artifacts/evidence.rs, links them against the shlex the
crate locks, and adds a main that reads hex command lines and prints, per
line, shlex::split, the words shlex::Shlex yields, and steps as JSON.

    python3 oracle/steps_ref.py WORK    builds WORK/steps_ref, prints its path
"""
import os
import re
import subprocess
import sys
from pathlib import Path

work = Path(sys.argv[1])
tree = Path(os.environ['RUST_TREE'])
source = (tree / 'loop/src/hourly/artifacts/evidence.rs').read_text()
lock = (tree / 'Cargo.lock').read_text()
version = re.search(r'name = "shlex"\nversion = "([^"]+)"', lock).group(1)
home = Path(os.environ.get('CARGO_HOME', Path.home() / '.cargo'))
shlex = [p for p in (home / 'registry/src').glob(f'*/shlex-{version}') if (p / 'src/lib.rs').exists()]
assert shlex, f'shlex {version} is not in the Cargo registry'


def item(header):
    """The item that starts at header, through its closing brace or semicolon."""
    start = source.index(header)
    start = source.rindex('\n', 0, start) + 1
    while source[source.rindex('\n', 0, start - 1) + 1:start].lstrip().startswith(('///', '#[')):
        start = source.rindex('\n', 0, start - 1) + 1
    if header.startswith('const'):
        return source[start:source.index(';\n', start) + 1]
    depth = end = 0
    for end in range(source.index('{', start), len(source)):
        depth += {'{': 1, '}': -1}.get(source[end], 0)
        if depth == 0:
            break
    return source[start:end + 1]


parts = [item('const SEPARATORS'), item('pub(crate) struct Step'), item('fn assignment('), item('pub(crate) fn steps(')]
main = r'''
fn hex(word: &str) -> String {
    format!("\"{}\"", word.bytes().map(|b| format!("{b:02x}")).collect::<String>())
}

fn list(words: &[String]) -> String {
    format!("[{}]", words.iter().map(|w| hex(w)).collect::<Vec<_>>().join(","))
}

fn main() {
    use std::io::BufRead;
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let bytes: Vec<u8> = (0..line.len()).step_by(2).map(|i| u8::from_str_radix(&line[i..i + 2], 16).unwrap()).collect();
        let text = String::from_utf8(bytes).unwrap();
        let split = shlex::split(&text).map_or("null".to_owned(), |w| list(&w));
        let iter = list(&shlex::Shlex::new(&text).collect::<Vec<_>>());
        let steps = steps(&text).map_or("null".to_owned(), |steps| {
            let rows: Vec<_> = steps
                .iter()
                .map(|s| {
                    let joined = s.joined.as_deref().map_or("null".to_owned(), hex);
                    format!("[{joined},{},{}]", list(&s.assignments), list(&s.words))
                })
                .collect();
            format!("[{}]", rows.join(","))
        });
        println!("{{\"split\":{split},\"iter\":{iter},\"steps\":{steps}}}");
    }
}
'''
work.mkdir(parents=True, exist_ok=True)
(work / 'steps_ref.rs').write_text('\n\n'.join(parts) + '\n' + main)
subprocess.run(['rustc', '--edition', '2018', '--crate-type', 'lib', '--crate-name', 'shlex', '-O', '--cap-lints', 'allow',
                '-o', work / 'libshlex.rlib', shlex[0] / 'src/lib.rs'], check=True)
subprocess.run(['rustc', '--edition', '2021', '-O', '--extern', f'shlex={work / "libshlex.rlib"}',
                '-o', work / 'steps_ref', work / 'steps_ref.rs'], check=True)
print(work / 'steps_ref')
