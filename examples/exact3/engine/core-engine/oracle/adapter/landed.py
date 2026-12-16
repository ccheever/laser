"""Call only module transforms. Group installers otherwise reset Cargo.lock."""
from pathlib import Path
import os
import re
import shutil
import subprocess
import sys


def link(abi, package, name, source, prefix, owner=None):
    """Add an isolated provider without overwriting the window route ABI."""
    target = abi / name
    target.mkdir(exist_ok=True)
    lib = 'lib' + name + '.a'
    args = [os.environ['LASER'], 'build', source, '--release', '--lean',
            '--symbol-prefix', prefix, '--emit-abi', target, '--static-lib', abi / lib]
    if owner:
        args += ['--owner', owner]
    subprocess.run(args, check=True)
    bindings = package / 'ce-bindings'
    shutil.copyfile(target / (source.stem + '.rs'), bindings / (name + '.rs'))
    with (bindings / 'lib.rs').open('a') as f:
        f.write(f'\npub mod {name} {{ include!("{name}.rs"); }}\n')
    build = bindings / 'build.rs'
    code = build.read_text().replace('fn main() {', f'''fn main() {{
    println!("cargo:rerun-if-changed={{}}/{lib}", env!("CE_ABI"));
    println!("cargo:rustc-link-lib=static={name}");''', 1)
    build.write_text(code)


def provider(abi, package, name, expression, prefix):
    path = abi / (name + '.lsrk')
    path.write_text(subprocess.check_output(
        [sys.executable, '-B', '-c', 'import providers;print(providers.' + expression + '())'],
        text=True, env=dict(os.environ, PYTHONPATH='oracle')))
    if expression == 'scene':
        path.write_text(Path('vendor/base/006/text.lsrk').read_text() + '\n' + path.read_text())
    link(abi, package, name, path, prefix)


def drawing(src, abi, package, install):
    # The group's full installer also edits the core-link and scene
    # configurations for its native feature tests. Leave those to its check.
    from adapter import flight
    import deps
    import owners
    path = abi / 'draw_deps.lsrk'
    path.write_text(deps.select())
    link(abi, package, 'draw_deps', path, 'ce_draw_dep_')
    for name in owners.extras():
        path = owners.stage(abi / ('drawing_' + name), name, False)
        link(abi, package, name, path, 'ce_drawing_' + name + '_', owners.owners.get(name))
    code = (src / 'drawing.rs').read_text()
    code = install.body(code, 'requires_draws', (install.here / 'select.rs').read_text(), '')
    code = code.replace('std::mem::take(&mut self.resources.ready)', 'self.resources.drain()')
    a = code.index('        if core.view.scene.session()')
    b = code.index('        #[cfg(exact_app_calls)]', a)
    code = code[:a] + (install.here / 'new.rs').read_text() + code[b:]
    code = code.replace('self.draws.counts', 'self.draws.counts()').replace('self.draws.visits', 'self.draws.visits()')
    code = code.replace('self.draws.seed_scan = true', 'self.draws.seed()')
    tables = 'vendor/engine/core-plan/bytecode/tables.rs'
    shutil.copy(tables, src / 'ce_draw_columns.rs')
    shutil.copy('vendor/plan/values/transport.rs', src / 'ce_draw_transport.rs')
    (src / 'drawing.rs').write_text(flight.apply(code).replace('draw_k', 'ce_bindings'))
    for part in ('records', 'resources'):
        code = (install.here / (part + '.rs')).read_text().replace('draw_k', 'ce_bindings')
        code = code.replace('draw_deps::', 'ce_bindings::draw_deps::')
        code = code.replace('env!("CE_DRAW_COLUMNS")', '"ce_draw_columns.rs"')
        code = code.replace('env!("CE_DRAW_TRANSPORT")', '"ce_draw_transport.rs"')
        (src / ('draw_' + part + '.rs')).write_text(code)


def inspection(src, install):
    # The source-map mirror lives in the disposable contract dependency.
    # Give it the same bindings as the engine without replacing Cargo.lock.
    rust = Path(os.environ['RUST_TREE'])
    tree = src.parents[2]
    lock = tree / 'Cargo.lock'
    updated = install.locations(rust, tree, lock.read_text())
    lock.write_text(updated.replace('"inspect-k"', '"ce-bindings"'))
    for child in ('Cargo.toml', 'src/map.rs'):
        file = tree / 'contract/cli' / child
        file.write_text(file.read_text().replace('inspect-k', 'ce-bindings').replace('inspect_k', 'ce_bindings'))
    file = src / 'canonical.rs'
    code = file.read_text().replace('use std::collections::BTreeMap;', '')
    canonical = Path('oracle/adapter/canonical.rs').read_text()
    file.write_text(install.replace(code, 'canonical', canonical).replace('inspect_k', 'ce_bindings'))
    file = src / 'development/mod.rs'
    code = install.compile_app(install.patch(file.read_text()), install.replace)
    code = install.runtime(install.development(code), install.replace)
    code = install.selection(install.publication(code, install.replace))
    file.write_text(code.replace('inspect_k', 'ce_bindings'))


def main(package, abi):
    sys.path.insert(0, str(Path('oracle').resolve()))
    from adapter import install
    src = package / 'src'
    name = Path.cwd().name
    if name == 'data':
        install.install(package)
        facts = src / 'data.rs'
        code = facts.read_text()
        start = code.index('        update(&mut next);', code.index('    pub fn update_host_facts('))
        stop = code.index('\n    }', start)
        transfer = Path(__file__).with_name('facts_update.rs').read_text().rstrip()
        facts.write_text(code[:start] + transfer + code[stop:])
        state = src / 'state.rs'
        state.write_text(state.read_text().replace('!self.surface_messages.is_empty() as u64',
                                                   '(self.surface_messages.len() != 0) as u64'))
        return
    if name == 'origin':
        install.install_source(src)
        return
    if name == 'inspect':
        inspection(src, install)
        return
    if name == 'projection':
        link(abi, package, 'sizes', Path('intrinsics.lsrk').resolve(), 'ce_sizes_', 'CeProjectionSizes')
        install.install(src)
        path = src / 'image_sizes.rs'
        path.write_text(path.read_text().replace('ce_bindings::host::', 'ce_bindings::sizes::host::'))
        path = src / 'publication.rs'
        code = path.read_text().replace('site.zip(held)', 'site.zip(held.as_deref())')
        # LayoutOutput::pinned_bottom exists only on exact_native.
        code = code.replace('row.layout.is_some_and(|l| l.pinned_bottom()) as u32];', '0];')
        code = code.replace('{facts[13] = presentation.target as u32;}',
                            '{facts[13] = presentation.target as u32; '
                            'facts[14] = row.layout.is_some_and(|l| l.pinned_bottom()) as u32;}')
        path.write_text(code)
        return
    if name == 'drawing':
        drawing(src, abi, package, install)
        return
    if name == 'routes':
        provider(abi, package, 'route_packet', 'bundle', 'ce_route_provider_')
        provider(abi, package, 'location', 'canonical', 'ce_route_location_')
        transforms = dict(covered=install.covered, routing=install.routing, dialogs=install.dialogs)
    elif name == 'input':
        link(abi, package, 'holds', Path('holds.lsrk').resolve(), 'ce_holds_', 'CeInputHolds')
        provider(abi, package, 'drop_payload', 'scene', 'ce_drop_payload_')
        transforms = dict(input=install.inputs, host_commands=install.host, input_scroll=install.scroll,
                          reorder=install.reorder, submit=install.submit,
                          gesture_commit=lambda s: install.part('gesture') + '\n' + s[s.index('#[cfg(test)]'):])
    elif name == 'publish':
        owner = abi / 'behind.lsrk'
        files = Path('join.list').read_text().splitlines()
        source = '\n'.join(Path(f).read_text() for f in files[:files.index('publisher.lsrk') + 1])
        owner.write_text(re.sub(r'^from .+ import .+\n', '', source, flags=re.M))
        link(abi, package, 'behind', owner, 'ce_behind_', 'CePublishQueue')
        transforms = {k: (lambda s, k=k: install.patch(k, s)) for k in ('publisher', 'publish')}
    else:
        raise ValueError(name)
    for module, transform in transforms.items():
        path = src / (module + '.rs')
        code = transform(path.read_text())
        if module == 'publisher':
            code = code.replace('k::host::', 'k::behind::host::')
        code = code.replace('routes_k::route', 'ce_bindings::route_packet')
        code = code.replace('input_k::scene_parse_reorder_drop_payload',
                            'ce_bindings::drop_payload::scene_parse_reorder_drop_payload')
        if module == 'covered':
            code = code.replace('last.keyed.by_key.iter()',
                                'last.keyed.by_key.keys().zip(last.keyed.by_key.values())')
        if module == 'input' and Path('../data/oracle/adapter/install.py').exists():
            code = code.replace('self.window.surface_messages.append(&mut messages)',
                                'self.window.surface_messages.extend(core::mem::take(&mut messages))')
        path.write_text(re.sub(r'\b' + name + r'_k\b', 'ce_bindings', code))


if __name__ == '__main__':
    main(*map(Path, sys.argv[1:]))
