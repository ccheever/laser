"""Extract the module's committed guard vectors with its K dependencies."""
from pathlib import Path
import re
import sys
import faults


def focused(path,probe,folder):
    name='test_forma_export_'+path.stem
    functions=faults.functions(probe.decode())
    if name not in functions:
        return False
    known=set(faults.functions(path.read_text()))
    known.add(name)
    def include(s):
        for call in re.findall(r'\b(\w+)\(',s):
            if call in functions and call not in known:
                known.add(call)
                include(functions[call])
                prefix.append(functions[call])
    prefix=['const FORMA_SHORT: u32=0xffffffff']
    for record in re.findall(r'^from .* import (\w+)',path.read_text(),re.M):
        prefix.append(re.search(r'(?m)^record '+record+r':\n(?:\t.*\n)+',probe.decode())[0])
    test=functions[name]
    include(path.read_text())
    include(test)
    (folder/'fast_before').write_text('\n'.join(prefix)+'\n')
    (folder/'fast_after').write_text('\n@export_abi\n'+test+f'\npub fn main() -> u32:\n\tif not {name}(): return 1\n\treturn 0\n')
    return True


if __name__=='__main__':
    folder=Path(sys.argv[2])
    path=Path(sys.argv[1])
    assert focused(path,sys.stdin.buffer.read(),folder)
    (folder/'mini.lsrk').write_bytes((folder/'fast_before').read_bytes()+re.sub(rb'(?m)^from .*\n',b'',path.read_bytes())+(folder/'fast_after').read_bytes())
