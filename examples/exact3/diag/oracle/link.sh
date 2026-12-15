if [ -n "${CHECK_ENV:-}" ]; then source "$CHECK_ENV"; fi
# Use the paths Cargo actually built, including the 1.100 per-package layout.
lib="$CARGO_TARGET_DIR/release"
args=()
while IFS= read -r archive; do
    args+=("-Ldependency=$(dirname "$archive")")
    case "$archive" in
      */libserde_json-*.rlib) args+=(--extern "serde_json=$archive") ;;
    esac
done < <(python3 - "$TMPDIR/ref-$(basename "$PWD")/artifacts.json" <<'PY'
import json,sys
for m in map(json.loads,open(sys.argv[1])):
    for f in m.get('filenames',[]):
        if f.endswith(('.rlib','.dylib','.so','.dll')): print(f)
PY
)
