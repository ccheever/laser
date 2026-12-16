"""An independent Cargo check for stock-body substitution.

Build the overlay from the generated native source with thread-local entry
bits on the eleven audited exports. The challenge changes bridge return values. The normal
differential driver and the generator use the original uninstrumented object.
"""
import re
import subprocess
from pathlib import Path

def install_guard(scratch,api):
    from challenge import changes
    names=list(changes)
    src=(scratch/'abi/api.c').read_text()
    for i,name in enumerate(names):
        src,n=re.subn(r'(?m)^uint32_t laser_'+name+r'\([^\n]*\) \{',
                      lambda m:m[0]+f'\n    ea_entered |= (1u<<{i});',src)
        assert n==1,name
    native=scratch/'guard'
    native.mkdir(exist_ok=True)
    (native/'api.c').write_text('''static _Thread_local unsigned ea_entered;
void ea_reset_bits(void) { ea_entered=0; }\nunsigned ea_entry_bits(void) { return ea_entered; }
'''+src)
    subprocess.run(['clang','-O3','-ffp-contract=off','-I',scratch/'abi','-c',native/'api.c','-o',native/'api.o'],check=True)
    subprocess.run(['ar','rcs',scratch/'libengine_k.a',native/'api.o'],check=True)
    import json
    runtime=Path('oracle/adapter/runtime.rs').read_text()
    test=Path('oracle/guard.rs').read_text().split('fn main()')[0]+runtime.replace(
        "MASK",str((1<<len(names))-1)).replace("NAMES",json.dumps(names))
    (api.parent/'ea_runtime.rs').write_text(test)
    (api.parent/'guard.stock').write_bytes((scratch/'guard.stock').read_bytes())
