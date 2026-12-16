"""Exercise the two owner capacity guards without allocating a 4 GiB arena."""
import json,os,subprocess
from stage import root,work

def check():
    src=(root/'storage.lsrk').read_text()
    helper=src[src.index('fn web_design_log_room'):src.index('owner WebDesignLog')]
    # Keep the condition, arguments and refusal from each call site. Stand
    # in only for the lengths of the otherwise multi-GiB input and arena.
    store=src.split('let size=used-old+text.len')[0].strip().splitlines()[-1].strip()
    mark=src.split('let item=WebDesignRoute(hash: web_design_hash(key)')[0].strip().splitlines()[-1].strip()
    doc=helper+f"""
record Length:
    len: u32

fn reserve(used, old: u32, text: Length) -> u32:
    {store}
    return 0

fn extend(data, key: Length) -> u32:
    {mark}
    return 0

pub fn test_store_capacity() -> bool:
    if reserve(used: 0xfffffff0, old: 4, text: Length(len: 19))!=0: return false
    return reserve(used: 0xfffffff0, old: 4, text: Length(len: 20))==1

pub fn test_mark_capacity() -> bool:
    if extend(data: Length(len: 0xfffffff0), key: Length(len: 15))!=0: return false
    return extend(data: Length(len: 0xfffffff0), key: Length(len: 16))==1
"""
    (work/'capacity.lsrk').write_text(doc.replace('    ', '\t'))
    data=json.loads(subprocess.check_output([os.environ['LASER'],'test','capacity.lsrk','--json'],cwd=work))
    entry,=data.pop('entries')
    assert data['ok'] and not data['entry_errors'] and entry['status']=='complete'
    assert {t['name'] for t in entry['tests'] if t['status']=='passed'}=={'test_store_capacity','test_mark_capacity'}
    return data

if __name__=='__main__': print(check())
