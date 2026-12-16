"""Instrument only a disposable copy. The six test files never change."""
import os
import shutil
from pathlib import Path

HERE = Path(__file__).resolve().parent
PORT = HERE.parents[1]
LISTS = PORT / 'lists/oracle'


def replace(path, needle, replacement):
    text = path.read_text()
    assert text.count(needle) == 1, (path, needle)
    path.write_text(text.replace(needle, replacement))


def workspace(rust, dest):
    if not dest.exists():
        target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
        ignore = shutil.ignore_patterns('target', '.git', 'node_modules')
        def skip(directory, names):
            return set(ignore(directory, names)) | {
                n for n in names if (Path(directory) / n).resolve() == target}
        shutil.copytree(rust, dest, symlinks=True, ignore=skip)
    return dest / 'engine/core-plan/src'


def install(rust, dest):
    src = workspace(rust, dest)
    for f in ['lib.rs', 'state/actions.rs', 'state/data.rs', 'state/list/feedback.rs', 'lists/index/geometry.rs', 'lists.rs', 'inspection.rs', 'lists/cells.rs', 'lists/margin.rs']:
        shutil.copyfile(rust / 'engine/core-plan/src' / f, src / f)
    path = src / 'lists/index/geometry.rs'
    name = '    pub fn window_led('
    replace(path, name, '    #[cfg(not(test))]\n' + name + path.read_text().split(name)[1].split(' {')[0]
            + ' {\n        self.reference_window(offset, viewport, lead, pins)\n    }\n    fn reference_window(')
    with path.open('a') as f:
        f.write((HERE / 'windows.rs').read_text())
    # Use the same fact encoding and reference calls as the lists group.
    shutil.copyfile(LISTS / 'adapter/facts.rs', src / 'lists/facts.rs')
    probe = (LISTS / 'probe.rs').read_text().split('#[cfg(test)]')[0]
    probe = probe.replace('bytes.hash(&mut hash);', '''bytes.hash(&mut hash);
    eprintln!("PLAN {} {:016x}", std::thread::current().name().unwrap(), hash.finish());''')
    (src / 'lists/probe.rs').write_text(probe)
    for file, text in [('lists.rs', '\nmod facts;\npub(crate) mod probe;\n'),
                       ('lists/margin.rs', (LISTS / 'words.rs').read_text()),
                       ('lists/cells.rs', (LISTS / 'program.rs').read_text())]:
        with (src / file).open('a') as f:
            f.write(text)
    marker = '    let mut a = Admission::default();'
    replace(src / 'inspection.rs', marker, '    crate::lists::probe::harvest::<SELECT>(p,links,host);\n' + marker)
    events(src)




def events(src):
    """Observe the same public call boundaries on both sides of the comparison."""
    with (src / 'lib.rs').open('a') as f:
        f.write('\n' + (HERE / 'events.rs').read_text())
    def observe(file, method, args, before=''):
        path = src / 'state' / file
        code = path.read_text()
        name = f'fn {method}('
        assert code.count(name) == 1
        start = code.index(' {\n', code.index(name)) + 3
        end = code.index('\n    }', start)
        body = code[start:end]
        returns = code[code.index(' -> ', code.index(name), start)+4:start-3]
        returns = returns.split(' -> ')[-1]
        path.write_text(code[:start] + before + f'''
        let result = (|| -> {returns} {{
{body}
        }})();
        #[cfg(test)]
        crate::cp_window_cases_event(format_args!({args}));
        result''' + code[end:])

    observe('actions.rs', 'invoke',
            '"action {} {} {:016x} {result:?}", id.0, params.len(), crate::cp_window_cases_input(params)')
    observe('data.rs', 'deliver_answer_at', '"delivery {} {input:?} {result:?}", cap.ticket()',
            '#[cfg(test)] let input = value.as_ref().ok().map(|v| crate::cp_window_cases_input(std::slice::from_ref(v)));')
    feedback = 'list/feedback.rs'
    observe(feedback, 'report_window', '''"feedback {id:?} {} {:?}",
        offset.to_bits(), result.as_ref().map(|w| (w.offset.to_bits(), w.maximum.to_bits(),
        w.measured, w.reached_start, w.reached))''')
    observe(feedback, 'window_position',
            '"position {id:?} {:?}", result.map(|(x, y)| (x.to_bits(), y.to_bits()))')
    observe(feedback, 'seek_row', '"seek {list_id:?} {key:?} {block:?} {outer:?} {force} {result:?}"')
