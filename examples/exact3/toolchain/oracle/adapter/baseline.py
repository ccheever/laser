"""Distinguish a pre-existing Rust test failure from a changed result."""
from collections import Counter
import re
import subprocess


def outer_results(text):
    # An exact-test child can print its own failure and filtered summary
    # inside the parent's captured panic. Preserve the real failed case.
    child = re.compile(
        r'^running 1 test\ntest (?P<name>[^\n]+) \.\.\. FAILED\n'
        r'\nfailures:\n\nfailures:\n    (?P=name)\n\n'
        r'test result: FAILED\. 0 passed; 1 failed; 0 ignored; 0 measured; '
        r'[1-9]\d* filtered out; finished in [^\n]+$', re.M)

    def remove_echo(match):
        name = match['name']
        parent = text[:match.start()].rsplit('\ntest result: ', 1)[-1]
        if (f'test {name} ... FAILED\n' in parent and
                f'---- {name} stdout ----\n' in parent):
            return '[captured child failure]'
        return match[0]

    return child.sub(remove_echo, text)


def outcome(text, code):
    text = outer_results(text)
    counts = re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored', text)
    failed = sorted(re.findall(r'^[.s]*test ([^\n]+?) \.\.\. FAILED$', text, re.M))
    totals = [sum(int(row[i]) for row in counts) for i in range(3)]
    # A compiler failure, abort, missing test batch or undiagnosed nonzero
    # status must never be made equivalent to an ordinary failed assertion.
    complete = bool(counts and sum(totals) and totals[1]==len(failed)
                    and ((not failed and code==0) or (failed and code==101)))
    tests = Counter(re.findall(r'^[.s]*test ([^\n]+?) \.\.\. ', text, re.M))
    complete = complete and sum(tests.values())==sum(totals)
    return dict(exit=code, passed=totals[0], failed=totals[1], ignored=totals[2],
                suites=len(counts), failures=failed, complete=complete),tests


def compare(stock, actual):
    a, names = stock
    b, observed = actual
    return bool(a['complete'] and b['complete'] and a==b and names==observed)


def run_suite(log,tree,command,env):
    # Python unittest emits progress to stderr while libtest prints names
    # on stdout. Merging the streams inline can split a name or its status.
    with log.open('wb') as stream:
        result=subprocess.run(command,cwd=tree,env=env,stdout=stream,stderr=subprocess.PIPE)
        stream.write(b'\n'+result.stderr)
    return result


def reference(work, tree, command, crate, env):
    symbols=work/(crate+'.stock.symbols')
    symbols.write_text('')
    setting=dict(env, XTC_SYMBOLS=str(symbols))
    for key in ('XTC_LIB','XTC_CALLS','XTC_STORAGE_CALLS','XTC_COMPRESS_CALLS','XTC_FETCH_SYMBOLS'):
        setting.pop(key,None)
    log=work/(crate+'.stock.log')
    result=run_suite(log,tree,command,setting)
    if symbols.stat().st_size:
        raise ValueError('reference executable used the K adapter')
    return outcome(log.read_text(errors='replace'),result.returncode)
