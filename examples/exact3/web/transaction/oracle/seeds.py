"""Name the complete input to each fresh mutation sweep."""
from pathlib import Path
import hashlib,csv,os,re

def required():
    return sorted(p.stem for p in Path('.').glob('*.lsrk')
                  if re.search(r'(?m)^(?:pub )?fn ',p.read_text()))

def inputs():
    types=Path(os.environ.get('WEB_TYPES','../types.lsrk')).resolve()
    paths={str(p):p for p in [Path('order'),Path('check.sh'),*Path('.').glob('*.lsrk'),
          *Path('vendor').rglob('*'),*Path('oracle').rglob('*')]
          if p.is_file() and '__pycache__' not in p.parts and p.suffix!='.pyc'}
    paths['../types.lsrk']=types
    paths['../shared/file_map.lsrk']=types.parent/'shared/file_map.lsrk'
    paths['../shared/adapter/file_map.rs']=types.parent/'shared/adapter/file_map.rs'
    digest=hashlib.sha256(os.environ['K_PIN'].encode()+b'\0')
    for name,path in sorted(paths.items()):
        digest.update(name.encode()+b'\0'+hashlib.sha256(path.read_bytes()).digest())
    return digest.hexdigest()

def collect(work,names,pin,inputs_hash):
    if inputs_hash!=inputs():raise ValueError('mutation inputs changed during sweep')
    out={}
    for name in names:
        p=work/'mutations'/(name+'.tsv')
        if not p.exists():continue
        with p.open() as f:rows=list(csv.DictReader(f,delimiter='\t',quoting=csv.QUOTE_NONE))
        key=hashlib.sha256((inputs_hash+'\0'+name).encode()).hexdigest()
        out[name]=dict(inputs=key,compiler_pin=pin,seeded=len(rows),
                       refused=sum(r['result']=='refused' for r in rows),
                       sites=[int(r['line']) for r in rows])
    return out
