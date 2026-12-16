import os, re
from pathlib import Path

def source():
    return '\n'.join(fragment(Path(f)) for f in Path('join.txt').read_text().splitlines())

def fragment(path):
    src=path.read_text()
    if path.name=='reason.lsrk':
        peer=Path(os.environ.get('CP_ADMISSION_LISTS','../lists/advice.lsrk'))
        src=peer.read_text()+'\n'+src
    if path.name=='entry.lsrk':
        types=Path(os.environ.get('CP_ADMISSION_TYPES','../types.lsrk')).read_text()
        shared=re.search(r'^pub record CpLinks:\n(?:\t.*\n)+',types,re.M)[0]
        src=src.replace('from "types.lsrk" import CpLinks',shared)
    return src.expandtabs(2)

def selection_tests():
    lines=Path('oracle/selection.vec').read_text().splitlines()
    words=[int(v) for row in lines[:256] for v in row.split()]
    assert len(words)==1280
    traces=''.join('\\x%02x'%x for n in words for x in n.to_bytes(4,'little'))
    body=Path('oracle/driver.lsrk').read_text()
    body+='\n@export_abi\npub fn test_cp_admission_drivers() -> u32:\n'
    body+='  let traces=b"'+traces+'"\n'
    body+='  let failures=b"\\x00\\x03\\x04\\x05\\x07"\n'
    body+='  for i in 0..<1280:\n    if cp_admission_trace(bits:i/5,failure:as_u32(failures[i%5]))!=traces.read_u32_le(i*4): return i+1\n  return 0\n'
    return body+checks('usage',lines[256:])

def checks(name,rows):
    body='@export_abi\npub fn test_cp_admission_'+name+'() -> u32:\n'
    for i,test in enumerate(rows):
        body+='  if not ('+test+'): return '+str(i+1)+'\n'
    return body+'  return 0\n'

def lookup_tests():
    body=Path('oracle/lookup_tests.lsrk').read_text()
    for i,row in enumerate(Path('oracle/lookup.vec').read_text().splitlines()):
        key,h,values=row.split('\t')
        packed=''.join('\\x%02x'%x for n in values.split() for x in int(n).to_bytes(4,'little'))
        body+='\n@export_abi\npub fn test_cp_admission_lookup_%d() -> u32:\n'%i
        body+='  let answers=b"'+packed+'"\n'
        body+='  for i in 0..<80:\n    if cp_admission_lookup_trace(key:b"'+key+'",host:'+h+',i:)!=answers.read_u32_le(i*4): return i+1\n  return 0\n'
    return body

def suite_for(name):
    if name=='instructions':
        body=Path('oracle/instructions_tests.lsrk').read_text()
        for i,row in enumerate(Path('oracle/instructions.vec').read_text().splitlines()):
            kind,data=row.split()
            packed=''.join('\\x%02x'%x for x in bytes.fromhex(data))
            body+='\n@export_abi\npub fn test_cp_admission_sends_%d() -> u32:\n'%i
            body+='  return cp_admission_send_cases(kind:b"'+kind+'",expected:b"'+packed+'")\n'
        return body
    if name=='lookup': return lookup_tests()
    if name in ('entry','findings','reason'): return Path('oracle',name+'_tests.lsrk').read_text()
    if name=='status': return ''
    if name=='admission': return Path('oracle/counts.lsrk').read_text()
    if name=='selection': return selection_tests()
    private=Path('oracle',name+'_tests.lsrk')
    return checks(name,Path('oracle',name+'.vec').read_text().splitlines())+(private.read_text() if private.exists() else '')

def tests():
    return ''.join(suite_for(Path(f).stem) for f in Path('join.txt').read_text().splitlines())

def verify(data):
    assert data['ok'] and data['passed'] and data['failed']==0 and not data['entry_errors']
    assert [(e['path'],e['status']) for e in data['entries']]==[('suite.lsrk','complete')]
    assert data['passed']==tests().count('pub fn test_cp_')
