"""Account for all assigned cases inside the full unfiltered suite."""
import json
from pathlib import Path
import re


def selected(work,compiler,joined):
    text=(work/'adapter0.log').read_text()
    expected=[case for case in Path('oracle/cases.txt').read_text().splitlines()
              if 'shapes_extra_' not in case]
    assert len(expected)==len(set(expected))==17
    cases={}
    for case in expected:
        matches=re.findall(r'^test '+re.escape(case)+r' \.\.\. (.+)$',text,re.M)
        cases[case]=matches[0] if len(matches)==1 else matches
    result=dict(compiler=compiler,source='exact-static-web full suite',cases=cases,
                passed=sum(v=='ok' for v in cases.values()))
    Path('focused.json').write_text(json.dumps(result,indent=2)+'\n')
    Path('joined.json').write_text(json.dumps(joined,indent=2)+'\n')
    return result


if __name__=='__main__':
    import os
    current=json.loads(Path('evidence.json').read_text())
    assert current['compiler']==os.environ['K_PIN']
    result=selected(Path(os.environ['CARGO_TARGET_DIR'])/'shapes-work',
                    current['compiler'],current['joined'])
    assert result['passed']==17,result
    print('All 17 assigned cases passed in the full suite.')
