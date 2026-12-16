"""Require a complete three-arm entry for every selected suite."""
import runpy
import subprocess


def parity(core, work, laser, driver):
    report = work / (driver + '.json')
    result = subprocess.run([laser, 'test', driver, '--target=native64', '--json',
                             '--native-timeout-ms', '3600000'], cwd=work, text=True,
                            stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    report.write_text(result.stdout)
    if result.returncode:
        print(result.stderr[:1200], result.stdout[:1000], result.stdout[-300:], flush=True)
        result.check_returncode()
    verified = runpy.run_path(str(core / 'oracle/base/test_report.py'))['verified']
    names = verified(driver, report)
    print(driver, len(names), 'complete three-arm tests', flush=True)
    return len(names)
