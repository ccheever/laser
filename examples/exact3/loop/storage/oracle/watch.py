"""Independently check the nonterminating binary-search mutant."""
import json,os,subprocess,tempfile
from pathlib import Path
import piece

def verify():
    row,=[r for r in json.loads(Path('oracle/render-faults.json').read_text())['rows']
          if r['source']=='while lo<hi:' and r['became']=='<=']
    node=subprocess.check_output(['node','-p','process.execPath'],text=True).strip()
    with tempfile.TemporaryDirectory() as directory:
        d=Path(directory)
        original=piece.source('render',d)
        for faulty in (False,True):
            text=original
            if faulty:
                assert text.count(row['source'])==1
                text=text.replace(row['source'],'while lo<=hi:')
            text+='\n@export_abi\npub fn lo_storage_probe() -> u32:\n\tif test_lo_storage_debug_bytes(): return 0\n\treturn 1\n'
            (d/'guard.lsrk').write_text(text)
            subprocess.run([os.environ['LASER'],'build','guard.lsrk','--dev','--lean','--target=wasm32',
                            '-o','batch.wasm'],cwd=d,stdout=subprocess.DEVNULL,check=True)
            try:
                result=subprocess.check_output([node,Path('oracle/probe.cjs').resolve(),'batch.wasm'],
                                              text=True,cwd=d,timeout=6)
            except subprocess.TimeoutExpired:
                if not faulty: raise
                return dict(file=row['file'],line=row['line'],normal='pass',mutant='timeout',seconds=6)
            assert not faulty and result.strip()=='0'
    raise AssertionError('lost the search termination witness')
