"""Independent audit spellings, in the report's M0 through M13 order."""
from pathlib import Path

audit_faults = [
    (' and rows[prev+1]==rows[3*next+1]', ''),
    ('op>=12 and op<=32', 'op>=12 and op<=31'),
    ('rows[3*key+2]!=1', 'rows[3*key+2]==0'),
    ('if rows[pos+1]<5', 'if rows[pos+1]<=5'),
    ('if plan.len<24 or rows.len%3!=0', 'if plan.len<28 or rows.len%3!=0'),
    ('0..<total: memo[i]=0', '1..<total: memo[i]=0'),
    ('if next==CE_BAD: return 0', 'if next==CE_BAD+1: return 0'),
    ('if (n>>32)==as_u64(CE_SPACE): return -1', 'if (n>>32)==as_u64(CE_SPACE): return 0'),
    ('rows[prev+1]==rows[3*next+1]', 'rows[prev+1]==rows[3*next]'),
    ('if plan.len<24 or rows.len%3!=0', 'if plan.len>=0 or rows.len%3!=0'),
    ('rows[pos+1]>plan.len-reply', 'reply+%rows[pos+1]>plan.len'),
    ('key=1+slots+id', 'key=slots+id'),
    (' and (next>slots or cache.at(memo[next]-1)!=4)', ''),
    (' and enclosing.eq_at(0,key)', ''),
]

def audit_mutant(body, index):
    file = 'rows.lsrk' if index == 13 else 'constants.lsrk'
    src = Path(file).read_text()
    old, new = audit_faults[index]
    assert body.count(src) == 1 and src.count(old) == 1, old
    return body.replace(src, src.replace(old, new))

def with_limits(body):
    return body+'\n'+Path('oracle/private.lsrk').read_text()+'\n'+Path('oracle/boundaries.lsrk').read_text()
