"""The parent joiner assembles the provider and its web lower consumer."""
import json, os, sys, subprocess
from pathlib import Path

def combined(work):
    root=Path.cwd()
    sys.path.insert(0,str(root.parent/'oracle'))
    import join
    evidence={'groups':['embed','sanitize','facts','edits','lower','expressions'],'compiler_pin':os.environ['K_PIN']}
    try:
        os.chdir(root.parent)
        join.build(evidence['groups'],work,evidence)
    finally:
        sys.path.pop(0)
        os.chdir(root)
    path=work/'joined/webjoined.wasm'
    evidence['lower_roster']=int(subprocess.check_output(['node','oracle/wasm.mjs',path]))
    Path('oracle/combined.json').write_text(json.dumps(evidence,indent=2)+'\n')
    return evidence

if __name__=='__main__':
    combined(Path(os.environ['TMPDIR']))
