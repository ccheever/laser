"""Reapply the reviewer's 28 independent mutations, one at a time."""
from pathlib import Path
import subprocess

# File, unique source anchor, fragment to replace, replacement, replay group
cases = [
    ('budget','if sandbox: return 16','16','17','codec'),
    ('codec','if parent>=index','>=','>','codec'),
    ('codec','if total>256','256','257','codec'),
    ('codec','if w.mode==0 and not sw_finite(f64_from_bits(x))','w.mode==0','false','codec'),
    ('codec_encode','if tag==2 and a>=w.calcs','>=','>','codec'),
    ('budget','n>w.text or n>w.strings','n>w.strings','false','bound'),
    ('vendor/engine/wire/budget','if remaining*64<cap: cap=remaining*64','*64','*32','codec'),
    ('style_ir','if f>15:','f>15','false','sir'),
    ('style_ir','if p==57: return t==20 and a>0','a>0','true','sir'),
    ('style_ir','if p==74: return keyword and a<=63','63','64','sir'),
    ('codec','if w.style>entries[0]','entries[0]','entries[0]+1','codec'),
    ('stream','if n>s.max_frame','>','>=','stream'),
    ('codec_encode','if n>32 and w.mode!=2','32','33','codec'),
    ('codec_encode','if w.scans>8','8','9','codec'),
    ('codec_encode','if w.mode==0 and w.err==0 and v!=0: t[w.i-1]=1','v!=0','false','codec'),
    ('codec','if (cols==0 and w.mode==0)','cols==0','false','codec'),
    ('codec','if w.sandbox: cap=16384','16384','16385','codec'),
    ('codec','if n>64 and w.mode!=2','64','65','codec'),
    ('codec','if sink>5 and w.mode==1','>5','>6','codec'),
    ('codec','edit w:, n: 16384)','16384','16385','codec'),
    ('codec','edit w:, n: 256)','256','257','codec'),
    ('style_ir','if (rank|order)<last','(rank|order)<last','false','sir'),
    ('codec','if w.err==0 and w.p!=src.len','w.p!=src.len','false','codec'),
    ('codec','if sw_same(b: src, a: key, d: keys[j])','sw_same(b: src, a: key, d: keys[j])','false','codec'),
    ('style_preset','if n>SW_MAX_STYLE_PRESETS or n>=entries.len','SW_MAX_STYLE_PRESETS','65','style'),
    ('codec','edit w:, n: 65536)','65536','65537','codec'),
    ('codec','edit w:, n: 4096)','4096','4097','codec'),
    ('codec','if n>16 and w.mode!=2: return sw_reject(edit w:, e: 5)\n\t\tfor i in 0..<n:\n\t\t\tif sw_scalar','16','17','codec'),
]

for i,(file,anchor,old,new,group) in enumerate(cases,1):
    path=Path(file+'.lsrk')
    text=path.read_text()
    assert text.count(anchor)==1 and old in anchor,(i,anchor)
    p=subprocess.run(['python3','oracle/probe.py','sw_'+group+'_',path,str(text.index(anchor)),anchor,anchor.replace(old,new),'--native'],text=True,capture_output=True)
    assert p.returncode==1 and p.stdout.startswith('FAIL test_sw_'+group+'_'),(i,p.stdout,p.stderr[-500:])
    print(f'M{i:02}',p.stdout.strip(),flush=True)
