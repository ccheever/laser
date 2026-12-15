"""Refuse bad placement, premature publication and duplicate diagnostics."""
from pathlib import Path
import os
import subprocess

source = Path('tests.lsrk').read_text()
edits = {
    'past': ('if k>=count: return invalid', 'if k>count: return invalid'),
    'oversize': ('if bits.len>limit:', 'if bits.len>=limit:'),
    'probe': ('if word<bits.len:', 'if false:'),
    'repeat': ('if (bits[word]&(as_u64(1)<<(k%64)))!=0:', 'if false:'),
    'short': ('if text.len<what.len:', 'if text.len<=what.len:'),
    'message': ('a row staged once', 'a row staged twice'),
    'length': ('words: bits.len, reason: 0', 'words: word, reason: 0'),
    'grow': ('var words=bits.len*2', 'var words=bits.len'),
    'cap': ('if words>limit:', 'if false:'),
    'bound': ('if k>=count or k/64>=bits.len:', 'if k>count or k/64>=bits.len:'),
    'size': ('if bits.len>(count-1)/64+1:', 'if false:'),
    'duplicate': ('if (bits[word]&mask)!=0:', 'if false:'),
    'refused': ('if decoded:', 'if true:'),
    'commit': ('if decoded:', 'if false:'),
    'preserve': ('bits[word]=bits[word]|mask', 'bits[word]=mask'),
    'bit': ('let mask=as_u64(1)<<(k%64)', 'let mask=as_u64(1)<<(k%63)'),
}
for name, (old, new) in edits.items():
    assert source.count(old) == 1, (name,old)
    Path('changed.lsrk').write_text(source.replace(old, new))
    p = subprocess.run([os.environ['LASER'], 'test', 'changed.lsrk', '--target=native64'],
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    Path(name+'.log').write_text(p.stdout)
    assert p.returncode and 'FAIL test_gc_stage_keys_' in p.stdout, (name, p.stdout[-240:])
    print('rejected',name,flush=True)
