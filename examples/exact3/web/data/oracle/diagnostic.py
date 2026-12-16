"""Use the diagnostic owner's joined module, with only the two consumed exports."""
from pathlib import Path
import hashlib, os, re, subprocess, tempfile

def provider(folder):
    diag=Path(os.environ['WEB_SHARED']).resolve().parent/'diag' if 'WEB_SHARED' in os.environ else Path('../../diag').resolve()
    with tempfile.TemporaryDirectory(dir=folder) as temp:
        subprocess.run(['python3','-B','oracle/join.py',temp],cwd=diag,check=True)
        src=Path(temp,'port.lsrk').read_text()
    # Both crates otherwise export laser_base_validate, laser_base_scalar etc.
    # Keep the implementations unchanged and make unrelated exports private.
    module=re.sub(r'(?m)^@export_abi\n','',src)
    module=re.sub(r'(?m)^pub fn (?!dg_(?:run|in_text)\()', 'fn ', module)
    # K shares even the owner's private record names across modules.
    # Give its two internal decimal conversion records distinct names.
    module=re.sub(r'\bbase_(Decimal|Width)\b',r'web_dg_base_\1',module)
    (folder/'diag.lsrk').write_text(module)
    return hashlib.sha256(src.encode()).hexdigest()

def attach(src,log):
    folder=src.parent
    log['lead_sha256']=log['sha256'].copy()
    log['diag_owner_sha256']=provider(folder)
    header,body=Path('diagnostic.lsrk').read_text().split('\n',1)
    src.write_text(header+'\n'+src.read_text()+'\n'+body.replace('\t','  '))
    log['sources'].append('data/diagnostic.lsrk')
    for path in (src,folder/'diag.lsrk'):
        log['sha256'][path.name]=hashlib.sha256(path.read_bytes()).hexdigest()
