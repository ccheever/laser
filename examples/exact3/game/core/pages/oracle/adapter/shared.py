"""Join the lead's published implementations with the real Pages and World providers."""
from pathlib import Path
import re,sys
core=Path(__file__).resolve().parents[3]
sys.path.insert(0,str(core/'oracle'))
from importlib.util import spec_from_file_location, module_from_spec
spec=spec_from_file_location("core_shared",core/"oracle/shared.py")
provider=module_from_spec(spec)
spec.loader.exec_module(provider)
internal=provider.internal

def append(native):
    # Same provider window as oracle/base/pagehash_provider.py. Pages is
    # already in the input, so don't repeat any of its private definitions.
    s=(core/'world/resources.lsrk').read_text()
    out=s[s.index('pub fn gc_resource_digest('):s.index('fn gc_resource_hash(')]
    out+=(core/'world/hash_plan.lsrk').read_text()
    for name in ('pagehash','blockbind','tickets','ordkeys'):
        path=core/'shared'/(name+'.lsrk')
        public=re.findall(r'^pub fn (\w+)\(',path.read_text(),re.M)
        src=internal(path)
        for fn in public:
            start='fn '+fn+'('
            line,=[line for line in src.splitlines() if line.startswith(start)]
            if native or 'Arena[' not in line:
                src=src.replace('\n'+line,'\n@export_abi\npub '+line,1)
        out+=src
    return out

if __name__=='__main__':
    src=Path('pages.lsrk').read_text()
    # Keep the module name pages on both targets for the ABI clients.
    for target in ('native64','wasm32'):
        p=Path(target)/'pages.lsrk'
        p.parent.mkdir(exist_ok=True)
        p.write_text(src+append(target=='native64'))
