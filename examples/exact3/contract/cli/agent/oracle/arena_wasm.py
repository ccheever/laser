"""The arena ABI reserves its own memory layout, including the stack."""
import subprocess
import sys
from wasm import commands


def arena_commands(module, profile):
    build, execute = commands(module, profile)
    del build[build.index('--wasm-ld-arg'):build.index('-o')]
    return build, execute


if __name__ == '__main__':
    module = sys.argv[1]
    profile = '--dev' if module in ('web', 'projection') else '--release'
    build, execute = arena_commands(module, profile)
    subprocess.run(build, check=True)
    subprocess.run(execute, check=True)
