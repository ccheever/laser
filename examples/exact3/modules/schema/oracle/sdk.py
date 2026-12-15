"""Probe both native arms, including sanitizer startup, on macOS."""
import os, re, shutil, signal, subprocess
from pathlib import Path

scratch = Path(os.environ['SCHEMA_SCRATCH'])
probe = scratch / 'link_probe.lsrk'
probe.write_text('pub fn test_probe() -> bool:\n  return true\n')


def test(sdk=None):
    env = os.environ.copy()
    if sdk:
        env['SDKROOT'] = str(sdk)
    # A broken sanitizer runtime can spin before main. Reap this probe's
    # subprocess group and fail promptly instead of hanging the whole check.
    with subprocess.Popen([env['LASER'], 'test', probe, '--json'], cwd=scratch,
                          env=env, text=True, stdout=subprocess.PIPE,
                          stderr=subprocess.STDOUT, start_new_session=True) as child:
        try:
            log, _ = child.communicate(timeout=60)
        except subprocess.TimeoutExpired:
            os.killpg(child.pid, signal.SIGKILL)
            child.communicate()
            raise SystemExit("Native compiler/sanitizer probe timed out with SDK " + env.get("SDKROOT","default"))
        return child.returncode, log


status, log = test()
if not status:
    raise SystemExit(0)

directories = set()
for name in re.findall(r'([^\s"\']+?\.sdk)/', log):
    directories.add(Path(name).parent)
if shutil.which('xcrun'):
    result = subprocess.run(['xcrun', '--sdk', 'macosx', '--show-sdk-path'],
                            text=True, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    if not result.returncode:
        directories.add(Path(result.stdout.strip()).parent)
if shutil.which('pkgutil'):
    files = subprocess.run(['pkgutil', '--files', 'com.apple.pkg.CLTools_macOS_SDK'],
                           text=True, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    for name in files.stdout.splitlines():
        if name.endswith('.sdk'):
            directories.add((Path(Path.cwd().anchor) / name).parent)
candidates = {p.resolve() for parent in directories for p in parent.glob('*.sdk')}
for sdk in sorted(candidates, reverse=True):
    if test(sdk)[0] == 0:
        print(sdk)
        break
else:
    raise SystemExit(log)
