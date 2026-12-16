"""Build the outbox Data client against the published K siblings."""
from pathlib import Path
import os
import subprocess
import sys

delivery = Path(__file__).resolve().parents[1]
shared = Path(os.environ.get('GC_DELIVERY_SHARED', delivery.parent / 'shared'))
modules = ['records.lsrk', 'shapes.lsrk', 'values.lsrk', 'gdr_core.lsrk',
           'gdr_fields.lsrk', 'gdr_codec.lsrk', 'gdr_construct.lsrk', 'payloadread.lsrk']
generators = ['wire_provider.py', 'mail_provider.py']


def stage(folder):
    folder.mkdir(exist_ok=True)
    for name in modules:
        target = folder / name
        if not target.exists():
            # The compiler requires siblings. Link to the actual provider.
            os.link(shared / name, target)
        assert target.samefile(shared / name)
    for name in generators:
        subprocess.run([sys.executable, shared.parent/'oracle/base'/name, shared.parent],
                       cwd=folder, check=True)


def library(out, name, lib):
    folder = out.resolve() / name
    stage(folder)
    source = folder / (name + '.lsrk')
    binding = folder / 'abi' / (name + '.rs')
    archive = folder.parent / ('lib' + lib + '.a')
    if binding.is_file() and archive.is_file():
        assert source.read_bytes() == (delivery / source.name).read_bytes()
    else:
        source.write_bytes((delivery / source.name).read_bytes())
        with (folder / 'build.log').open('w') as log:
            subprocess.run([os.environ['LASER'], 'build', source.name, '--release', '--lean',
                            '--target=native64', '--emit-abi', 'abi', '--static-lib', archive],
                           cwd=folder, stdout=log, check=True)
            subprocess.run([os.environ['LASER'], 'build', source.name, '--release', '--lean',
                            '--target=wasm32', '-o', name + '.wasm'],
                           cwd=folder, stdout=log, check=True)
    return binding


def build(out):
    records = library(out, 'registered', 'delivery_data')
    payload = library(out, 'payload', 'delivery_payload')
    binding = records.parent/'delivery.rs'
    binding.write_text(records.read_text() + """
pub mod payload {
    #[link(name = "delivery_payload", kind = "static")]
    extern "C" {}
""" + payload.read_text() + "}\n")
    return binding


if __name__ == '__main__':
    if sys.argv[1] == 'stage':
        stage(Path(sys.argv[2]))
    else:
        print(build(Path(sys.argv[1])))
