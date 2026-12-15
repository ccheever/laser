"""Join the portable module in dependency order, with each schema once."""
from pathlib import Path
import re

files='vendor/base/fields vendor/base/text vendor/base/number vendor/types/shared vendor/types/lead/url vendor/syntax/shared vendor/syntax/lex/text vendor/syntax/lex/lib vendor/syntax/lex/grammar_table data/escapes tags tree walk basic limits events arity url vnext guards history properties clock gates candidate memo rereads sends chords windows shortcuts sets actions footprint frame values eval facts format suggestions payload members advice view lib check entry'.split()

def join(root=Path.cwd()):
    # The syntax snapshot predates the signed -> is_signed label change.
    parts = []
    for n in files:
        source = (root/(n+'.lsrk')).read_text().expandtabs(2)
        if n == 'vendor/syntax/lex/lib':
            source = source.replace('as_u64(num), signed:', 'as_u64(num), is_signed:')
        parts.append(re.sub(r'(?m)^from .* import .*$', '', source))
    return '\n'.join(parts)
