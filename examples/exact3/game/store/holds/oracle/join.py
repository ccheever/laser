"""Check the complete store K graph against all committed replay families."""
import json
from pathlib import Path


def check(driver,work):
    driver.phase='join'
    records=Path('GROUPS.tsv').read_text().splitlines()[1:]
    groups={row.split('\t')[0]:{} for row in records}
    info=driver.combined(groups,work,driver.run,driver.verify,driver.digest)
    prod=driver.join(p for p in driver.sources(groups) if p.as_posix() not in driver.NATIVE)
    raw=Path('oracle/base/vectors.csv').read_text()
    raw+=''.join(p.read_text() for p in sorted(Path('.').glob('*/oracle/vectors.csv')))
    tests,counts=driver.generate(raw)
    files=['base/replay','life/replay','query/replay','holds/advice','save/replay',
           'paged/replay','page/table','page/decode']
    replay=driver.join([*(Path('oracle')/(name+'.lsrk') for name in files),
                        *sorted(Path('.').glob('*/oracle/replay.lsrk'))])
    suite=work/'replay.lsrk'
    suite.write_text(prod+'\n'+replay+'\n'+'\n'.join(tests.values()))
    driver.replay_graph(work/'graph',suite)
    result=json.loads(driver.run(driver.laser,'test',work/'graph/replay.lsrk','--json'))
    assert result['ok'] and result['passed']==len(tests) and result['entries'][0]['status']=='complete'
    data=dict(driver.report,command='./check.sh join',joined=info,tests=result['passed'],
              arms=result['arms'],families=counts,commands=driver.steps)
    Path('holds/oracle/join.json').write_text(json.dumps(data,indent=2)+'\n')
    print(info['declarations'],'declarations,',result['passed'],'test families',result['arms'])
