"""Inventory actual compiler output under the unchanged model, not a proof.

The designed word substitutions are in DESIGN.md. Compilers may select other
forms even when an operation has a supported direct lowering.
"""
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
EXT = ROOT.parent/'_src/a0b'
BUILD = ROOT.parent/'_src/a1/build'
LEAN = Path.home()/'.elan/toolchains/leanprover--lean4---v4.34.1/bin/lean'

def run(args,**kw):
    return subprocess.check_output(list(map(str,args)),text=True,**kw)

def main():
    pins = json.loads((HERE.parent/'gateway-bench/recorded/isa-summary.json').read_text())['model_files']
    for name,digest in pins.items():
        assert hashlib.sha256((ROOT/'validator/Validator/Arm64'/name).read_bytes()).hexdigest() == digest
    summary = {'model_files':pins,'lean':run([LEAN,'--version']).strip(),'arms':{}}
    for arm in ['proto','proto-novec']:
        binary = BUILD/(arm+'.dylib')
        dis = run(['xcrun','llvm-objdump','--macho','--disassemble','--no-symbolic-operands',binary])
        (BUILD/(arm+'-disassembly.txt')).write_text(dis)
        current,words = None,[]
        for line in dis.splitlines():
            if line.startswith('_') and line.endswith(':'):
                current = line[:-1]
            m = re.match(r'^\s*([0-9a-f]+):\s+((?:[0-9a-f]{2} ){3}[0-9a-f]{2})\s+(.*)$',line)
            if m and current:
                addr,octets,asm = m.groups()
                words.append({'address':addr,'word':int.from_bytes(bytes.fromhex(octets),'little'),'function':current,'asm':asm})
        assert len(words) > 1000, 'No/partial disassembly parsed'
        for name in {w['function'] for w in words}:
            addresses = [int(w['address'],16) for w in words if w['function'] == name]
            assert all(b-a == 4 for a,b in zip(addresses,addresses[1:])), 'Unparsed word'
        driver = BUILD/'AuditProto.lean'
        driver.write_text('import Validator.Arm64.Decode\nopen Validator.Arm64\nset_option maxRecDepth 20000\nset_option maxHeartbeats 0\ndef words : List Nat := [\n'+',\n'.join(str(w['word']) for w in words)+''']
def main : IO Unit := do
  for n in words do
    let tag := match decodeWithForm (BitVec.ofNat 32 n) with
      | none => "UNSUPPORTED"
      | some (name, _) => name
    IO.println tag
''')
        tags = run([LEAN,'--run',driver],env={**os.environ,'LEAN_PATH':str(EXT/'lean'),'TMPDIR':str(BUILD)}).splitlines()
        assert len(tags) == len(words),(len(tags),len(words))
        for word,tag in zip(words,tags):
            word['model_form'] = tag
        unsupported = [w for w in words if w['model_form'] == 'UNSUPPORTED']
        summary['arms'][arm] = {'binary_sha256':hashlib.sha256(binary.read_bytes()).hexdigest(),
          'static_words':len(words),'unsupported_sites':len(unsupported),
          'forms':dict(Counter(tags)),'unsupported':unsupported}
        print(arm,len(words),'words;',len(unsupported),'unsupported compiler-selected sites')
    (HERE/'recorded/compiler-isa.json').write_text(json.dumps(summary,indent=2)+'\n')

if __name__ == '__main__':
    main()
