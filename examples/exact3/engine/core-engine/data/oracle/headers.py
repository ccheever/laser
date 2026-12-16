"""Use the shared base table. Qualify private helpers already in the engine join."""
from pathlib import Path

def selected():
    kept=Path('vendor/engine/core-data/kept.lsrk').read_text()
    s=kept[kept.index('const CD_KEPT_VALIDATOR_BYTES'):kept.index('@export_abi\npub fn cd_fetch_uses_secret')].rstrip()
    for name in ('cd_white','cd_trim','cd_valid_validator','cd_ascii_word','cd_delimiter','CD_KEPT_VALIDATOR_BYTES'):
        s=s.replace(name,'CE_DATA_'+name if name.isupper() else 'ce_data_'+name)
    return s.replace('ce_valid(', 'ce_state_utf8(').replace('CD_NONE','0xffffffff')+'\n'

def base():
    s=Path('vendor/base/007/text.lsrk').read_text()
    return '\n'.join(s[s.index(anchor):s.index('\n',s.index(anchor))] for anchor in
            ('const BASE_PAGES:', 'const BASE_FLAGS:'))+'\n'+s[s.index('fn base_flags('):s.index('@export_abi\npub fn base_alphabetic')]+s[s.index('@export_abi\npub fn base_whitespace'):s.index('@export_abi\npub fn base_control')]
