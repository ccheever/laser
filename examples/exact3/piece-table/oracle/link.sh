if [ -n "${CHECK_ENV:-}" ]; then source "$CHECK_ENV"; fi
# Use the paths Cargo actually built, including the 1.100 per-package layout.
reference=$(cat "$s/reference.path")
args=()
while IFS= read -r archive; do
    args+=("-Ldependency=$(dirname "$archive")")
    case "$archive" in
      */lib"$crate".rlib) oracle_lib="$archive" ;;
      */libtoml-*.rlib) args+=(--extern "toml=$archive") ;;
      */libserde_json-*.rlib) args+=(--extern "serde_json=$archive") ;;
    esac
done < <(python3 - "$reference/artifacts.json" <<'PY'
import json,sys
for m in map(json.loads,open(sys.argv[1])):
    for f in m.get('filenames',[]):
        if f.endswith(('.rlib','.dylib','.so','.dll')): print(f)
PY
)
: "${oracle_lib:?Missing reference library in Cargo build output}"
