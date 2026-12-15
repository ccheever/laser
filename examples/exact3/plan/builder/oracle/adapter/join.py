"""Share the checked codec's column projection for unvalidated snapshots."""
from pathlib import Path
import sys
import re
here=Path(__file__).resolve().parent
root=here.parents[2]
sys.path.insert(0,str(root/'codec/oracle'))
from source import source

def session(methods='',helpers=''):
    codec=root/'codec/oracle/adapter'
    decode=(codec/'decode.lsrk').read_text()
    encode=(codec/'encode.lsrk').read_text()
    bridge=encode[:encode.index('@export_abi')]+encode[encode.index('fn plan_adapter_load'):encode.index('@export_abi\npub fn plan_adapter_image')]
    bridge+=decode[:decode.index('@export_abi')]
    bridge+=(here/'materialize.lsrk').read_text()
    bridge+=decode[decode.index('\tlet needed='):decode.index('@export_abi\npub fn plan_adapter_validate')]
    owner=(here/'owner.lsrk').read_text()
    return source((here/'flat.lsrk').read_text()+helpers+bridge+'\n'+owner+'\n'+methods)

if __name__=='__main__':
    print(session())
