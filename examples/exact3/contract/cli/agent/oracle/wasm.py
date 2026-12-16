"""Run every generated K test in the module on freestanding Wasm."""
import os
from pathlib import Path
import re
import subprocess
import sys


def cases(path):
    tests = re.findall(r'^pub fn (test_cli_\w+)\(\) -> bool:', path.read_text(), re.M)
    assert tests and len(tests) == len(set(tests))
    return tests


def commands(module, profile):
    path = module + '_test.lsrk'
    tests = cases(Path(path))
    exports = [arg for name in tests for arg in ('--wasm-export', 'laser_' + name)]
    output = module + '.wasm'
    build = [os.environ['LASER'], 'build', path, '--target=wasm32', profile, '--lean',
             *exports, '--wasm-ld-arg', '-z', '--wasm-ld-arg', 'stack-size=1048576', '-o', output]
    return build, ['node', 'wasm.js', output, *tests]


if __name__ == '__main__':
    build, execute = commands(sys.argv[1], '--dev')
    subprocess.run(build, check=True)
    subprocess.run(execute, check=True)
