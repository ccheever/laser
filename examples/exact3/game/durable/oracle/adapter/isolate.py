# The dependent runs hostless. Omit the unrelated optional native-window
# binary (GPU toolchain) and other packages' dev-only test dependencies.
from pathlib import Path
import re
p=Path('Cargo.toml')
p.write_text(re.sub(r'(?m)^members = .*$', 'members = ["hosted","durable"]', p.read_text()))
for manifest in [*Path(".").rglob("Cargo.toml"),Path("../apple/world/Cargo.toml")]:
    if manifest.parent in (Path('hosted'),Path('durable')): continue
    s=manifest.read_text()
    s=re.sub(r'(?ms)^\[(?:target\.[^\n]+\.)?dev-dependencies\].*?(?=^\[|\Z)', '', s)
    if manifest.parent==Path('fixtures/greybox'):
        s=re.sub(r'(?m)^default = \["native-window"\]', 'default = []',s)
        s=re.sub(r'(?m)^native-window = .*$', 'native-window = []',s)
        s=re.sub(r'(?m)^exact-game-native(-sound)? = .*$', '',s)
    if manifest.read_text()!=s: manifest.write_text(s)
