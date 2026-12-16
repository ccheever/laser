"""Time the ignored release workload after running the group check."""
import json
import os
from pathlib import Path
import re
import statistics
import subprocess
import sys

from cases import paths


def measure(here,work,pin):
    release={name:work/('release-'+name) for name in ['stock','adapted']}
    apps={name:paths(path/'result.log',path)['store'] for name,path in release.items()}
    args=['--exact','measure_one_late_page','--ignored','--nocapture']
    def run(name):
        fmt=['-l'] if sys.platform=='darwin' else ['-f','peak_kib=%M']
        raw=subprocess.check_output(['/usr/bin/time',*fmt,apps[name],*args],cwd=release[name],
                                    text=True,stderr=subprocess.STDOUT)
        assert '1 passed;' in raw,raw
        data={n:int(t) for n,t in re.findall(r'sparse (\d+) ns/query (\d+)',raw)}
        assert set(data)=={'1024','8192'}
        data['rss_bytes']=(int(re.search(r'(\d+)\s+maximum resident set size',raw)[1])
             if sys.platform=='darwin' else int(re.search(r'peak_kib=(\d+)',raw)[1])*1024)
        return data
    pairs=[]
    for i in range(-2,11):
        order=['stock','adapted'] if i%2 else ['adapted','stock']
        pair={key:run(key) for key in order}
        pair['repeat']=run('stock')
        if i>=0:
            print(pair,flush=True)
            pairs.append(pair)
    def quartiles(key,metric):
        changes=[(p[key][metric]/p['stock'][metric]-1)*100 for p in pairs]
        return [round(n,2) for n in statistics.quantiles(changes,method='inclusive')]
    report=dict(command='./check.sh sparse',args=args,pairs=pairs,compiler_pin=pin,
                rust_pin=os.environ['EXACT3_PIN'],paired_percent_quartiles={
                  n:{key:quartiles(key,n) for key in ['adapted','repeat']} for n in ['1024','8192']},
                median_peak_bytes={name:statistics.median(p[name]['rss_bytes'] for p in pairs)
                                   for name in pairs[0]})
    print(report['paired_percent_quartiles'],report['median_peak_bytes'])
    (here/'sparse.json').write_text(json.dumps(report,indent=2)+'\n')
