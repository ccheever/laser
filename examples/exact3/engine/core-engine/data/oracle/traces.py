from pathlib import Path
import json,re

def carrier(report):
    result=Path('oracle/carrier_tests.lsrk').read_text()
    rows=Path('oracle/carrier.tsv').read_text().splitlines()
    report['drives']=len(rows)
    for i,line in enumerate(rows):
        r,w,f,j,flag,rest=line.split(' ',5)
        v,t=re.findall(r'\[.*?\]',rest)
        verdicts=''.join(map(str,json.loads(v)))
        trace=''.join(chr(40+(x//100)*10+x%100) for x in json.loads(t))
        trace=trace.replace('\\','\\\\')
        result+=f'''
pub fn test_ce_drive_{i}() -> bool:
\treturn ce_data_trace(rounds: {r}, width: {w}, fence: {f}, reject: {j}, fenced: {flag}, expected: b"{verdicts}", trace: b"{trace}")
'''
    return result
