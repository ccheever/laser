"""Join the used arithmetic definitions, leaving the snapshot unchanged."""
from pathlib import Path
s=Path("vendor/base/002/number.lsrk").read_text()
print(s[s.index('record base_Width:'):s.index('fn base_exact(')])
print(s[s.index('@export_abi\npub fn base_digits'):s.index('fn base_render(')])
