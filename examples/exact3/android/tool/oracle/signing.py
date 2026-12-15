"""Select shared declarations without rewriting or duplicating digest definitions."""
from pathlib import Path
import re

def unit(file,*names):
    text=Path('vendor/'+file+'.lsrk').read_text()
    if not names: return text
    return '\n'.join(re.search(r'(?ms)^(?:pub )?fn '+name+r'\(.*?(?=^\S|\Z)',text).group() for name in names)

def source():
    return '\n'.join((
        unit('data/crypto/sha512','crypto_sha512_start','crypto_sha512_part'),
        unit('trust/field'), unit('trust/ed25519'),
        unit('modules/subtle-crypto/error','sc_text','sc_decimal'),
        unit('modules/subtle-crypto/kdf','sc_wide'),
        unit('modules/subtle-crypto/ed')))
