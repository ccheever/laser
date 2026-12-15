"""Join the text and number operations used by this crate from base 006."""
from pathlib import Path

base = Path('vendor/base')
print((base / 'text.lsrk').read_text().split('// Case data')[0])
fields = (base / 'fields.lsrk').read_text()
print(fields[fields.index('record base_Width:'):fields.index('pub record BaseJsonStep:')])
s = (base / 'number.lsrk').read_text()
print(s[s.index('fn base_format_width('):s.index('fn base_exact(')])
print(s[s.index('@export_abi\npub fn base_digits'):s.index('fn base_render(')])
