from pathlib import Path
import sys
import re

fixture = Path(sys.argv[1]).read_text()
body = fixture[fixture.index('#[derive'):fixture.index('fn check<')]
# The private replacement validator is exercised by a mutation in the replay.
body = re.sub(r'        if SKIP .*?\n        }', '', body, flags=re.S)
Path('fixture.rs').write_text(body)
Path('registration.rs').write_text(Path(__file__).with_suffix('.rs').read_text())
