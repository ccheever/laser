"""Select core-eval declarations as core-plan bytecode's own join does."""
import re
def provider(path):
    blocks=re.split(r'(?=^(?:pub )?(?:fn|const|record) )',path.read_text(),flags=re.M)
    names='CE_WIDTH ce_instruction' if path.name=='wire.lsrk' else 'CE_BAD CE_SPACE'
    if path.name=='motion.lsrk': names='cp_press_opacity_active cp_press_scale_active'
    return '\n'.join(next(b for b in blocks if re.match(r'(?:pub )?(?:fn|const) '+n+r'\b',b)).replace('@export_abi\n','') for n in names.split())
