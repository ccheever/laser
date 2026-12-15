# The lead owns the shared tree. Verify the input, then refresh only the
# disposable join so an older integration checkout also runs current base.
base="$src/../../base"
cp -R "$src" "$here/syntax"
src="$here/syntax"
python3 -B "$base/refresh.py" --write "$src/vendor/base"
python3 -B "$base/refresh.py" "$src/vendor/base" | tee base.log
python3 -B - "$src/vendor/base" <<'PYTHON'
from pathlib import Path
import re,sys
report = Path('base.log').read_text()
snapshot = re.search(r'files match (\d+), copied 0', report)[1]
(Path(sys.argv[1])/'SNAPSHOT').write_text(snapshot+'\n')
PYTHON
