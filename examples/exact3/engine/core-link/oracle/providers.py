"""Select core-eval declarations as core-plan bytecode's own join does."""
import re
def provider(path):
    blocks=re.split(r'(?=^(?:pub )?(?:fn|const|record) )',path.read_text(),flags=re.M)
    if path.name=='presentation.lsrk': names='cp_native_whole_turn'
    if path.name=='types.lsrk': return path.read_text()
    if path.name=='strings.lsrk': names='CE_BAD CE_LONG CE_SPACE CE_UNCHANGED ce_writer ce_byte ce_copy ce_put'
    if path.name=='numbers.lsrk': names='ce_uint'
    if path.name=='locale.lsrk': names='ce_part ce_piece'
    if path.name=='wire.lsrk': names='CE_WIDTH CE_OP_NAMES CE_HANDLERS CE_ARITY CE_ROSTER CE_CALLS ce_name ce_roster ce_jump_op ce_instruction ce_failure ce_lower ce_named ce_link_error ce_linked_body'
    if path.name=='words.lsrk': names='cp_native_eq'
    if path.name=='tables.lsrk': names='cp_native_tables_is_refresh_owner cp_native_tables_binding_is_refreshing'
    if path.name=='motion.lsrk': names='cp_press_opacity_active cp_press_scale_active'
    return '\n'.join(next(b for b in blocks if re.match(r'(?:pub )?(?:fn|const) '+n+r'\b',b)).replace('@export_abi\n','') for n in names.split())
