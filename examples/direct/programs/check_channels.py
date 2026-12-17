"""@ref LLP 0048.005#revision — replay the decoded six-word arithmetic lemma."""
from check_programs import run
from pathlib import Path
import re
import subprocess as sp
import sys

src=Path(__file__).resolve().parent
stereo=src.parent/'stereo'
lean=src.parents[2]/'lean/LaserCheck'
compiler=Path(sys.argv[1]).resolve()
words=run(compiler,['stages'])['stages']
claim=(lean/'LaserCheck/RegionCredits.lean').read_text()
claim+='\n'+(stereo/'Halves.lean').read_text().replace('import Std','')
claim+='\n'+(src/'Channels.lean').read_text()
claim+='\nopen Laser.RegionCredits Channels\n'
claim+=f'def linked : Words := {words}\n'
for name,subtract,pc in [('side','false',10),('center','true',21)]:
    claim+=f'theorem {name}Decoded : deployed linked {subtract} = schedule (action {subtract}) := by decide +kernel\n'
    claim+=f'#print axioms {name}Decoded\n#check matchesK {name}Decoded\n'
    for position,bit in [(pc,0x2000),(6,0x01000000)]:
        altered=words.copy()
        altered[position]^=bit
        claim+=f'example : deployed {altered} {subtract} ≠ schedule (action {subtract}) := by decide +kernel\n'
# The dependency reports are part of the result. In particular, Lean
# can otherwise exit successfully with a placeholder in a proof.
reply=sp.run(['lean','-j2','-DwarningAsError=true','--stdin'],
             cwd=lean,input=claim,text=True,stdout=sp.PIPE,stderr=sp.STDOUT)
print(reply.stdout,end='')
reply.check_returncode()
for theorem in ['Stereo.both','Channels.channels','Channels.matchesK',
                'sideDecoded','centerDecoded']:
    prefix="'"+theorem+"' "
    report,=[s[len(prefix):] for s in reply.stdout.splitlines() if s.startswith(prefix)]
    if report=='does not depend on any axioms':
        continue
    found=re.fullmatch(r'depends on axioms: \[([^\]]+)\]',report)
    assert found and set(found[1].split(', '))<={'propext','Classical.choice','Quot.sound'},report
