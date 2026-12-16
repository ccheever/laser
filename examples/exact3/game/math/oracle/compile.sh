# Consume only the dependency graph Cargo just built. Paths differ by host.
python3 - <<'PY'
import json
from pathlib import Path
rlibs = {}
for line in Path('artifacts.jsonl').read_text().splitlines():
    item = json.loads(line)
    if item['reason'] == 'compiler-artifact':
        for path in item['filenames']:
            if path.endswith('.rlib'):
                rlibs[item['target']['name']] = Path(path)
args = ['-Ldependency='+str(p) for p in sorted({lib.parent for lib in rlibs.values()})]
for name in ('exact_game_data', 'exact_game_math', 'libm'):
    args.extend(['--extern', name+'='+str(rlibs[name])])
Path('dependencies.args').write_text('\n'.join(args)+'\n')
PY
compile_oracle() {
    local name="$1"
    shift
    (cd "$RUST_TREE/game"
     rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 "@$O/dependencies.args" \
        "$here/oracle/$name.rs" "$@" -o "$O/$name")
}
