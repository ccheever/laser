"""Opcode constants that share a dispatch range still have a wire identity."""
from pathlib import Path
import re


def opcode_test():
    result = ['@export_abi', 'pub fn test_vm_opcode() -> u32:']
    for line in Path('oracle/ops.txt').read_text().splitlines():
        byte, name = line.split()
        suffix = re.sub('([a-z])([A-Z])', r'\1_\2', name).upper()
        result.append(f'\tif VM_OP_{suffix}!={byte}: return {int(byte)+1}')
    return '\n'.join(result)+'\n\treturn 0\n'
