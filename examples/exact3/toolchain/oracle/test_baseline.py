"""Keep captured child output separate from the original libtest suite."""
from pathlib import Path

from adapter.baseline import compare, outcome, outer_results


def check():
    echo = Path(__file__).with_name('deadline-failure.txt').read_text()
    case = 'seeded_optional_parts_share_the_origin_deadline'
    failed = f'test {case} ... FAILED\n'
    prefix = 'running 31 tests\n'+''.join(f'test pass_{i} ... ok\n' for i in range(30))
    raw = prefix+failed+'\n'+echo
    row, names = outcome(raw, 101)
    assert row['complete'] and row['suites']==1 and row['failed']==1
    assert row['failures']==[case] and row['passed']==30 and names[case]==1
    assert outer_results(echo)==echo
    assert outer_results(raw.replace(' stdout ----', ' stderr ----'))!=outer_results(raw)
    assert not outcome(raw, 0)[0]['complete']
    assert not outcome(raw.replace(failed, '', 1), 101)[0]['complete']
    assert not compare((row, names), outcome(raw.replace(case, 'another_case'), 101))
    duplicate = outcome(raw+raw, 101)
    assert duplicate[0]['failed']==2 and duplicate[1][case]==2
    assert not compare((row, names), duplicate)
    assert not outcome('build failed', 101)[0]['complete']
    print('Nested failure, repeated suite, wrong name, incomplete and build failure controls passed')


if __name__=='__main__':
    check()
