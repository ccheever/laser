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
# The first serde artifact may be a target dependency. Match the build profile
# of toml instead of relying on Cargo's order or its target directory layout.
build_serde=$(python3 - "$reference/artifacts.json" <<'PYLIB'
import json,sys
artifacts=[a for a in map(json.loads,open(sys.argv[1])) if a.get('reason')=='compiler-artifact']
level=next(a['profile']['opt_level'] for a in artifacts if a['target']['name']=='toml')
print(next(f for a in artifacts if a['target']['name']=='serde' and a['profile']['opt_level']==level for f in a['filenames'] if f.endswith('.rlib')))
PYLIB
)
args+=(--extern "serde=$build_serde")
export TABLE_TYPES="$s/table_types.rs"
sed -n '/^use serde::Deserialize;/,/^fn main() {/ { /^fn main() {/!p; }' "$reference/diag/build.rs" > "$TABLE_TYPES"
