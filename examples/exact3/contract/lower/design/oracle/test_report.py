"""Check the entire explicit test entry after the process has exited zero."""
import json

def checked_tests(output,path):
    report=json.loads(output)
    entries=report['entries']
    if (report['test_report_version']!=2 or report['ok'] is not True or
            report['entry_errors'] or report['failed'] or report['failures'] or
            report['fuel_exhausted'] or
            set(report['arms'])!={'native-o3','native-asan-ubsan','pilot'} or
            [e['path'] for e in entries]!=[path] or entries[0]['status']!='complete'):
        raise SystemExit(f'{path} missing, failed or invalidated')
    tests=entries[0]['tests']
    if (not tests or len(tests)!=report['passed'] or
            any(t['status']!='passed' for t in tests) or
            len({t['name'] for t in tests})!=len(tests)):
        raise SystemExit(f'{path} incomplete test results')
    print(path,len(tests),'three-arm tests passed',flush=True)
    return {t['name'] for t in tests}
