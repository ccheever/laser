set -eu
python3 oracle/fixtures.py
python3 oracle/link.py oracle/harvest.rs -o "$S/harvest"
"$S/harvest"
