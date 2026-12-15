"""Use the crate's own component definitions and counter tables as inputs."""
import os
import re


def prepare(lane, work):
    store = lane/'rust/game/store'
    source = (store/'tests/tools.rs').read_text()
    fixture = source[source.index('use exact_game_data'):source.index('/// The source line')]
    table = (store/'src/work.rs').read_text()
    counters = re.findall(r'^    (\w+) = (\w+);', table, re.M)
    faults = re.findall(r'^    (\w+),', table.split('pub enum Fault {')[1].split('\n}')[0], re.M)
    present = (store/'src/present_work.rs').read_text()
    tags = re.findall(r'^    (\w+),', present.split('pub enum PresentFault {')[1].split('\n}')[0], re.M)
    fields = re.findall(r'pub (\w+): u64,', present)
    path = work/'inputs.rs'
    path.write_text(fixture + '\nfn observations() {\n' +
                    ''.join(f'counter(Count::{name}, Counters::{getter});\n'
                            for getter, name in counters) +
                    ''.join(f'fault(Fault::{f});\n' for f in faults) +
                    ''.join(f'present(PresentFault::{f} as u32);\n' for f in tags) +
                    ''.join(f'field({i}, |p| &mut p.{f});\n' for i, f in enumerate(fields)) +
                    '}\n')
    os.environ['STORE_INPUTS'] = str(path)
    for name, stop in [('fallback', '#[test]'), ('dense', '/// The writes both')]:
        test = (store/'tests'/(name + '.rs')).read_text()
        path = work/(name + '.rs')
        path.write_text(test[test.index('use exact_game_data'):test.index(stop)])
        os.environ['STORE_' + name.upper()] = str(path)
    # Keep the hash test's constructors, fixture and literal row inputs.
    # Each observed root also checks the fixture's uncached path.
    source = (store/'tests/hash.rs').read_text()
    hashes = source[source.index('use exact_game_data'):source.index('/// Two rows')]
    first, second = re.findall(r'for index in (\[[\d, ]+\])', source)
    one, other = re.findall(r'root\((Words\(\[.*?\]\))\)', source)
    row = source[source.index('let row = Words::<8>'):source.index('    let mut seen')]
    flip = source[source.index('let mut flipped'):source.index('            seen.push(root(flipped))')]
    path = work/'hash.rs'
    path.write_text(hashes + f'''
fn two() -> [Words<2>; 2] {{ [{one}, {other}] }}
fn base() -> Words<8> {{ {row} row }}
fn change(row: Words<8>, bit: usize) -> Words<8> {{ {flip} flipped }}
const TWO: [u32; 2] = {first};
const MANY: [u32; 2] = {second};
''')
    os.environ['STORE_HASH'] = str(path)
