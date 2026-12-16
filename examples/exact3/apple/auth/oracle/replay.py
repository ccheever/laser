"""Standalone replay driver used on the isolated copies created by kmutate."""
import json, os, subprocess, sys, tempfile
from pathlib import Path

def joined():
    chunks=[]
    for p in Path('sources').read_text().splitlines():
        data=Path(p+'.lsrk').read_text()
        if p=='vendor/oauth/config':
            # The rest of config opens the controller and requires its frame.
            data, marker, _ = data.partition('@export_abi\npub fn oa_field(')
            assert marker and 'pub fn oa_url(' in data
            data='\n'.join('\t'*((len(l)-len(l.lstrip(' ')))//2)+l.lstrip(' ') for l in data.splitlines())+'\n'
        chunks.append(data)
    return '\n'.join(chunks)

def cases():
    return '\n'.join(Path('oracle',p+'.lsrk').read_text() for p in ['vectors','cases','hold_cases','project_cases'])

if __name__=='__main__':
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as directory:
        p=Path(directory)/'probe.lsrk'
        p.write_text(joined()+'\n'+cases())
        result=subprocess.run([os.environ['LASER'],'test',p,'--json'],stdout=subprocess.PIPE,text=True)
        print(result.stdout[-1500:])
        sys.exit(result.returncode)
