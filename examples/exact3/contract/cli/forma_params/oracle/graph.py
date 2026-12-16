"""Join the graph group's published path policy and Rust path vectors."""
from pathlib import Path

source=Path('../graph/sources.lsrk')
vectors=Path('../graph/oracle/beside.tsv')

def tests():
    lines=['','@export_abi','pub fn test_cli_fp_design_path() -> bool:']
    for row in vectors.read_text().splitlines():
        *_,named,app,exists,expected=row.split()
        lines.append(f'\tif cli_design_path_in(parent: true,named: {named},app: {app},exists: {exists},overlay: false,beside: 12)!={expected}: return false')
    lines+=['\tif cli_design_path_in(parent: false,named: 0,app: true,exists: true,overlay: true,beside: 1)!=CLI_FP_NONE: return false',
            '\tif cli_design_path_in(parent: true,named: 0,app: false,exists: false,overlay: true,beside: 1)!=0: return false',
            '\treturn cli_design_path_in(parent: true,named: CLI_FP_NONE,app: true,exists: false,overlay: true,beside: 1)==1']
    return '\n'.join(lines)+'\n'
