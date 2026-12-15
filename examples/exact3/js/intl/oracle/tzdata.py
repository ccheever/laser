"""Project chrono-tz's pinned static data into LE columns. No Rust runs."""
import re
from struct import pack

def project(path, only=None):
    raw=(path/'src/prebuilt/timezones.rs').read_text()
    names=dict(re.findall(r'Tz::(\w+) => "([^"]+)",',raw))
    blocks=re.findall(r'Tz::(\w+) => \{\s+const REST: (.*?)rest: REST',raw,re.S)
    assert len(names)==len(blocks)==597,(len(names),len(blocks))
    tables={}
    for symbol,block in blocks:
        name=names[symbol].encode('ascii')
        if only and name not in only: continue
        first=re.search(r'first: FixedTimespan \{\s+utc_offset: (-?\d+),\s+dst_offset: (-?\d+),',block)
        rows=re.findall(r'\((-?\d+), FixedTimespan \{ utc_offset: (-?\d+), dst_offset: (-?\d+),',block)
        assert len(rows)==block.count('FixedTimespan {')-1
        tables[name]=[(-(1<<63),*first.groups())]+rows
    buf=bytearray(pack('<I',len(tables)))
    data=bytearray()
    for name,rows in sorted(tables.items()):
        p=4+16*len(tables)+len(data)
        buf+=pack('<IIII',p,len(name),p+len(name),len(rows))
        data+=name
        for at,standard,summer in rows:
            data+=pack('<qii',int(at),int(standard),int(summer))
    return buf+data
