"""An independent Cargo check for stock-body substitution.

Build the overlay from the generated native source with thread-local entry
bits on the eleven audited exports. No changes to return paths. The normal
differential driver and the generator use the original uninstrumented object.
"""
import re
import subprocess
from pathlib import Path

def install_guard(scratch,api):
    names='''ea_valid_segment ea_view_project ea_view_default ea_lookup_edges
        ea_lookup_segment ea_sample_status ea_view_message ea_collection_kind
        ea_collection_id ea_origin_detail ea_page_message'''.split()
    src=(scratch/'abi/api.c').read_text()
    for i,name in enumerate(names):
        src,n=re.subn(r'(?m)^uint32_t laser_'+name+r'\([^\n]*\) \{',
                      lambda m:m[0]+f'\n    ea_entered |= (1u<<{i});',src)
        assert n==1,name
    native=scratch/'guard'
    native.mkdir(exist_ok=True)
    (native/'api.c').write_text('''static _Thread_local unsigned ea_entered;
unsigned ea_entry_bits(void) { return ea_entered; }
'''+src)
    subprocess.run(['clang','-O3','-ffp-contract=off','-I',scratch/'abi','-c',native/'api.c','-o',native/'api.o'],check=True)
    subprocess.run(['ar','rcs',scratch/'libengine_k.a',native/'api.o'],check=True)
    test=Path('oracle/guard.rs').read_text().split('fn main()')[0]+'''
fn main(){
    let observed=observe();
    assert_eq!(ea_k::entry_bits(),MASK,"missing native viewport or collection call");
    assert_eq!(observed,include_str!("guard.stock"));
    eprintln!("native API guard matched {} calls",ea_k::entry_bits().count_ones());
}
'''.replace("MASK",str((1<<len(names))-1))
    (api.parent/'ea_runtime.rs').write_text(test)
    (api.parent/'guard.stock').write_bytes((scratch/'guard.stock').read_bytes())
