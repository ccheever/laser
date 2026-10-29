#!/bin/sh
# @ref LLP 0002.003#34-producers — replay the fixed allocator and all checked proposals in dependency order.
set -eu
cd "$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
export PYTHONDONTWRITEBYTECODE=1
../validator-inline/regenerate.sh
python3 screen.py prepare
python3 - <<'PY'
import screen
for name in ('promotion-only', 'promotion-clean'):
    screen.common.instrument.load_generated(name)
    screen.common.bind_image(name)
PY
python3 certificate.py
python3 definedness.py
# The historical context-free proposal has interference failures; the checked
# return-matched context proposal is generated next, as in the original proof.
python3 refined.py --allow-failures
python3 context.py
python3 links.py
python3 pointers.py
shasum -a 256 -c inputs.sha256
