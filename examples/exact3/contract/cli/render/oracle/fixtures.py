"""Select the pinned tests' own constructors and intercept their observable calls."""
import re


def take(text, start, end):
    a = text.index(start)
    return text[a:text.index(end,a)]


def calls(text, module):
    names = re.findall(r'#\[test\]\s*fn (\w+)\(\)', text)
    assert names and len(names)==text.count('#[test]')
    return ''.join(f'println!("case\\t{module}::{name}"); {name}();\n' for name in names)


def assemble(src):
    fmt = (src/'tests/it/fmt.rs').read_text()
    editor = (src/'tests/it/unsaved.rs').read_text()
    build = (src/'src/build.rs').read_text()
    main = (src/'src/main.rs').read_text()
    # Reuse the actual build and symbol option selectors for accepted commands.
    options = take(build,'struct Options', 'fn parent(')
    for field in ['input', 'stdin', 'stdin_as']:
        options = options.replace('    '+field+':', '    pub '+field+':', 1)
    options = options.replace('struct Options','pub struct Options').replace('fn options(', 'pub fn options(')
    flags = take(main[main.index('fn symbols('):], 'let (mut stdin,', '    let args = rest;')
    # The full round trip (including its ahead ledger, shapes, envelopes and
    # plan comparisons) runs unmodified in both Cargo suites. Here only select
    # the source list and capture the two printer calls on each file in order.
    corpus = take(fmt, 'fn repo()', '#[test]')
    first = re.search(r'#\[test\]\s*fn (\w+)\(\)',fmt)[1]
    other = fmt[fmt.index('#[test]',fmt.index('fn envelope(')):]
    fmt_body = other.replace('.output()', '.capture(&file)').replace('#[test]', '')
    wait = 'child.wait_with_output().unwrap()'
    assert editor.count(wait)==1
    unsaved = editor[editor.index('use std::'):].replace('#[test]', '').replace(wait, '''
    let output = child.wait_with_output().unwrap();
    crate::commands::editor(&dir.0, args, stdin, &output);
    output''')
    return f'''
#[allow(dead_code)] mod build {{ {options} }}
fn symbols(args: &[String]) -> (bool, Option<String>) {{
    {flags}
    assert!(stdin<=1 && editor==0);
    (stdin==1, rest.get(2).cloned())
}}
mod fmt {{
    use std::path::{{Path, PathBuf}};
    use std::process::Command;
    use crate::commands::Record;
    fn format(src: &str) -> Result<String, contract_syntax::SyntaxError> {{
        crate::formatted("app.contract", src)
    }}
    {corpus}
    fn {first}() {{
        for path in sources() {{
            let name = path.strip_prefix(repo()).unwrap().to_str().unwrap();
            let src = std::fs::read_to_string(&path).unwrap();
            let after = crate::formatted(name, &src).unwrap();
            assert_eq!(crate::formatted(name, &after).unwrap(), after);
        }}
    }}
    {fmt_body}
    pub fn harvest_cases() {{ {calls(fmt, 'fmt')} }}
}}
mod unsaved {{
    {unsaved}
    pub fn harvest_cases() {{ {calls(editor, 'unsaved')} }}
}}
'''
