set -eu
driver="$EXACT3_DIR/engine/wire/oracle"
bash "$driver/check.sh" stdlib oracle/sources
bash oracle/import.sh
