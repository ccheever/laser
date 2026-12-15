"""Supply an index for Exact3 snapshots that arrive without Git metadata."""
import os
from pathlib import Path
import shutil
import subprocess
import sys

def copy(tree, dest):
    if dest.exists():
        shutil.rmtree(dest)
    shutil.copytree(tree, dest, symlinks=True, ignore=shutil.ignore_patterns('.git', 'target'))
    for args in (['init','-q'], ['add','--force','--all']):
        subprocess.run(['git', *args], cwd=dest, check=True)

# Wrap an intact private function and retain the original body for the oracle.
def intercept(path, name, observation):
    s = path.read_text()
    assert s.count('fn '+name+'(')==1, name
    start = s.index('fn '+name+'(')
    end = s.index('{',start)
    head = s[start:end]
    saved = head.replace('fn '+name, 'fn stock_'+name)
    path.write_text(s[:start]+head+'{\n'+observation+'\n}\n'+saved+s[end:])


bypasses = dict(gate='false', hourly_host='Platform::Linux', price='0', hard_over='false',
                file_unit='None', control='false', game_path='false', literal='false',
                read_only_prepare='false')


def overlay(tree, dest, adapter=False):
    copy(tree, dest)
    folder=dest/'loop/src'
    module=folder/'units.rs'
    files={'game_path':'game_scope.rs', 'literal':'table_checks.rs',
           'read_only_prepare':'table_checks.rs'}
    arms={
        'gate': ('self.stock_gate()', 'self.gate', 'gate(self.gate)'),
        'hourly_host': ('self.stock_hourly_host()', 'self.platform.map(|x| x as u32)',
                        'host(self.platform)'),
        'price': ('self.stock_price()', '(self.measured_ms,self.budget_ms)',
                  'price(self.measured_ms,self.budget_ms)'),
        'hard_over': ('self.stock_hard_over(cpu,wall)', '(self.measured_ms,self.budget_ms,cpu,wall)',
                      'hard(self.measured_ms,self.budget_ms,cpu,wall)'),
        'file_unit': ('stock_file_unit(path)', 'path','file(path)'),
        'control': ('stock_control(path)', 'path','control(path)'),
        'game_path': ('stock_game_path(path)', 'path','game(path)'),
        'literal': ('stock_literal(word)', 'word','literal(word)'),
        'read_only_prepare': ('stock_read_only_prepare(command)', 'command','prepare(command)'),
    }
    for name,(call,arg,port) in arms.items():
        path=folder/'units'/files[name] if name in files else module
        value='result as u32' if name=='hourly_host' else 'result'
        prefix='crate::units::lo_port::'
        body=prefix+port if adapter else f'''let result={call};
        crate::units::lo_record("{name}", {arg}, {value});
        result'''
        if adapter:
            body = f'''#[cfg(test)]
        if std::env::var("LOOP_UNIT_BYPASS").as_deref()==Ok("{name}") {{
            return {bypasses[name]}
        }}
        '''+body
        intercept(path,name,body)
    with module.open('a') as f:
        f.write('\n'+Path('oracle/adapter.rs' if adapter else 'oracle/capture.rs').read_text())
        if adapter:
            f.write('\n'+Path('oracle/contract.rs').read_text())
    with (folder/'units/table_checks.rs').open('a') as f:
        f.write('\npub(super) fn lo_prepare(v:&str) -> bool { read_only_prepare(v) }\n')


if __name__ == '__main__':
    overlay(Path(os.environ['RUST_TREE']),Path(sys.argv[1]))


def link(dest, path):
    folder=dest/'loop'
    shutil.copyfile(path/'abi/units.rs',folder/'src/lo_abi.rs')
    build=folder/'build.rs'
    build.write_text(build.read_text().replace('fn main() {', f'''fn main() {{
    println!(r"cargo:rustc-link-search=native={path}");
    println!("cargo:rustc-link-lib=static=units");'''))


def generator(tree, dest, path):
    copy(tree,dest)
    link(dest,path)
    folder=dest/'loop'
    examples=folder/'examples'
    examples.mkdir(exist_ok=True)
    (examples/'compare_units.rs').write_text('''fn main() {
        exact_loop::units::lo_compare(std::env::args().nth(1).as_deref()==Some("bench"));
    }''')
    with (folder/'src/units/budget.rs').open('a') as f:
        for name in ['price_data','price_compare','price_bench']:
            f.write('\n'+Path('oracle',name+'.rs').read_text())
    with (folder/'src/units.rs').open('a') as f:
        for name in ['adapter','compare']:
            f.write('\n'+Path('oracle',name+'.rs').read_text())
    with (folder/'src/units/table_checks.rs').open('a') as f:
        f.write('\npub(super) fn lo_prepare(v:&str) -> bool { read_only_prepare(v) }\n')
