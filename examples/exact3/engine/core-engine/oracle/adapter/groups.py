"""Install group implementation snippets against the single combined archive."""
from pathlib import Path
import subprocess
import sys

from .engine import replace, splice


def snippet(group, name):
    return (Path(group) / 'oracle/adapter' / (name + '.rs')).read_text()


def state(src):
    # Reuse the group's method transforms in isolation from the lead oracle's
    # imports. Its package installer would link a second set of bindings.
    for file, method in [('state', 'state'), ('clock_arm', 'clock')]:
        path = src / (file + '.rs')
        code = subprocess.check_output([
            sys.executable, '-B', '-c',
            "import sys;sys.path[:0]=['oracle','oracle/adapter'];import patch;"
            f"sys.stdout.write(patch.{method}(sys.stdin.read()))"],
            cwd='state', text=True, input=path.read_text())
        assert 'state_k::' in code
        if file == 'clock_arm':
            code = code.replace('use exact_core_plan::MAX_CLOCK;\n', '')
        path.write_text(code.replace('state_k::', 'ce_bindings::'))
    for file, module in [('journal', 'values'), ('refusal', 'fault')]:
        (src / (file + '.rs')).write_text(snippet('state', file).replace('state_k::', 'ce_bindings::'))
        (src / file).mkdir(exist_ok=True)
        (src / file / (module + '.rs')).write_text(snippet('state', module))


def windows(src):
    path = src / 'app.rs'
    code = path.read_text()
    for old, new in [
        ('closed: AtomicBool::new(false)', 'closed: AtomicBool::new(ce_bindings::ce_window_waker_new().unwrap()!=0)'),
        ('self.closed.store(true,', 'self.closed.store(ce_bindings::ce_window_waker_close().unwrap()!=0,'),
        ('if !self.closed.load(Ordering::Acquire) {', 'if ce_bindings::ce_window_waker_wake(self.closed.load(Ordering::Acquire) as u8).unwrap() {'),
        ('        self.closed.load(Ordering::Acquire)\n', '        ce_bindings::ce_window_waker_is_closed(self.closed.load(Ordering::Acquire) as u8).unwrap()\n')
    ]:
        code = replace(code, old, new)
    path.write_text(splice(code, '    pub fn route_table_digest(', '\n}\n\nimpl<const DATA:',
                           Path('oracle/adapter/windows.rs').read_text()) + '\n' + snippet('windows', 'fields'))


def fields(src):
    path = src / 'carried.rs'
    code = path.read_text()
    a = code.index('{', code.index('fn video_flags('))
    b = code.index('\n}', a) + 2
    path.write_text(code[:a] + """{
    ce_bindings::ce_fields_video_flags(video_columns(set), bundled).unwrap()
}
#[cfg(any(test, exact_native))]
""" + snippet('fields', 'video') + code[b:])
    sites = src / 'sites.rs'
    body = sites.read_text()
    sites.write_text(snippet('fields', 'sites').replace('fields_bindings::', 'ce_bindings::')
                     + '\n' + body[body.index('#[cfg(test)]'):])


def native(src):
    def read(name):
        return snippet('native', name).replace('ce_native_abi::', 'ce_bindings::')
    path = src / 'native.rs'
    path.write_text(splice(path.read_text(), '    /// The dialog, part, context-menu',
                           '#[cfg(test)]\n#[path = "native_dialog_tests.rs"]', '}\n' + read('dialogs')))
    (src / 'ce_packet.rs').write_text(read('packet'))
    (src / 'native_menus.rs').write_text(read('menus'))
    tab = src / 'tab_bar.rs'
    original = tab.read_text()
    tab.write_text(original[:original.index('impl<const SELECT')] + read('tabs') + read('tab_publish'))


def snapshot(src):
    path = src / 'style_snapshot/index.rs'
    index = snippet('snapshot', 'index').replace('snapshot_abi::index::', 'ce_bindings::')
    code = path.read_text().replace('Plan, RegionKind, RegionsId,', 'Plan, RegionsId,')
    path.write_text(splice(code, '        let mut root_items', '        let mut steps_by_code',
                           index) + '\n' + Path('snapshot/oracle/rows.rs').read_text())


def install(package):
    installed = []
    for adapter in (state, windows, fields, native, snapshot):
        if Path(adapter.__name__).is_dir():
            adapter(package / 'src')
            installed.append(adapter.__name__)
    return installed
