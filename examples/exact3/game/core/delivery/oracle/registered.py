"""Build the outbox Data client against the published K siblings."""
from pathlib import Path
import os
import subprocess
import sys

delivery = Path(__file__).resolve().parents[1]
shared = delivery.parent / 'shared'
modules = ['records.lsrk', 'shapes.lsrk', 'values.lsrk']


def build(out):
    folder = out.resolve() / 'registered'
    folder.mkdir(exist_ok=True)
    for name in modules:
        target = folder / name
        if not target.exists():
            # The compiler requires siblings. Link to the actual provider.
            os.link(shared / name, target)
        assert target.samefile(shared / name)
    source = folder / 'registered.lsrk'
    binding = folder / 'abi/registered.rs'
    archive = folder.parent / 'libdelivery_data.a'
    if binding.is_file() and archive.is_file():
        assert source.read_bytes() == (delivery / source.name).read_bytes()
    else:
        source.write_bytes((delivery / source.name).read_bytes())
        with (folder / 'build.log').open('w') as log:
            subprocess.run([os.environ['LASER'], 'build', source.name, '--release', '--lean',
                            '--target=native64', '--emit-abi', 'abi', '--static-lib', archive],
                           cwd=folder, stdout=log, check=True)
            subprocess.run([os.environ['LASER'], 'build', source.name, '--release', '--lean',
                            '--target=wasm32', '-o', 'registered.wasm'],
                           cwd=folder, stdout=log, check=True)
    return binding


if __name__ == '__main__':
    print(build(Path(sys.argv[1])))
