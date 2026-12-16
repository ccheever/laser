"""Append a private entry in scratch without changing any reference body."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tomllib
from address_cases import transform, instrument


def compile_oracle(work, run):
    root = Path(os.environ['RUST_TREE'])
    package = root/'web'
    result = run('cargo', 'build', '--offline', '--locked', '--release', '--manifest-path',
                 root/'Cargo.toml', '-p', 'exact-static-web', '--message-format=json')
    deps = tomllib.loads((package/'Cargo.toml').read_text())['dependencies']
    names = {name.replace('-', '_') for name in deps if name != 'exact-toolchain'}
    paths = {}
    folders = set()
    for line in result.splitlines():
        row = json.loads(line)
        if row.get('reason') == 'build-script-executed' and 'exact-static-web' in row['package_id']:
            out = row['out_dir']
        for filename in row.get('filenames', []):
            if filename.endswith(('.rlib', '.so', '.dylib')):
                folders.add(str(Path(filename).parent))
                name = row['target']['name']
                if name in names and row['profile']['opt_level'] != '0':
                    if name in paths and paths[name] != filename:
                        raise ValueError(f'conflicting {name} dependency')
                    paths[name] = filename
    assert paths.keys() == names, names-paths.keys()
    src = work/'src'
    if src.exists():
        shutil.rmtree(src)
    shutil.copytree(package/'src', src)
    shutil.copytree(package/'tests', work/'tests', dirs_exist_ok=True)
    with (src/'lib.rs').open('a') as f:
        f.write("""
mod web_facts_probe;
mod address_refusal_cases;
mod shared_plan_view;
#[cfg(web_list_compare)]
mod list_compare;
fn main() {
    #[cfg(web_list_compare)]
    if let Some(n) = std::env::args().nth(1) {
        return list_compare::compare(n.parse().unwrap());
    }
    web_facts_probe::run();
}
""")
    shutil.copyfile('oracle/list_compare.rs',src/'list_compare.rs')
    shutil.copyfile('oracle/vectors.rs', src/'web_facts_probe.rs')
    shutil.copyfile('../shared/adapter/plan_view.rs', src/'shared_plan_view.rs')
    (src/'address_refusal_cases.rs').write_text(transform((package/'tests/routes/address_refusal.rs').read_text())[0])
    (src/'address_payloads.rs').write_text(instrument((src/'address_payloads.rs').read_text()))
    args = [s for folder in sorted(folders) for s in ('-L', folder)]
    for name in sorted(paths):
        args.extend(['--extern', name+'='+paths[name]])
    (work/'deps.args').write_text('\n'.join(args)+'\n')
    binary = work/'original'
    api=work/'libwebfacts_api.rlib'
    run('rustc','--edition=2021','-O','-Cpanic=abort','--crate-name','webfacts_api',
        '--crate-type=rlib',work/'webfacts.rs','-o',api)
    linked = ['--cfg','web_list_compare','--extern','webfacts_api='+str(api),'-L',work,'-lstatic=webfacts']
    run('rustc', '--edition=2021', *linked, '-Cpanic=abort', '-Awarnings', src/'lib.rs',
        '@'+str(work/'deps.args'), '-o', binary, env=dict(os.environ, OUT_DIR=out,
            BINDINGS=str(work/'webfacts.rs'), CARGO_MANIFEST_DIR=str(package), CARGO_PKG_NAME='exact-static-web',
            CARGO_PKG_VERSION='0.1.0'))
    return binary


if __name__ == '__main__':
    d = Path(os.environ['CARGO_TARGET_DIR'])/'webfacts'
    d.mkdir(exist_ok=True)
    def run(*cmd, **kwargs):
        return subprocess.check_output(cmd, text=True, **kwargs)
    print(run(compile_oracle(d, run)), end='')
