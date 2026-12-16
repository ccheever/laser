set -euo pipefail
for f in prelude shader; do cmp oracle/vendor/"$f".lsrk ../render-core/keys/"$f".lsrk; done
cmp oracle/vendor/declarations.lsrk ../render-core/shared/contracts/declarations.lsrk
python3 oracle/renderer.py
rustc -C debug-assertions=no --edition=2021 "@$W/args" "$W/renderer.rs" -o "$W/renderer"
"$W/renderer" >"$W/renderer.hex"
cmp oracle/renderer.hex "$W/renderer.hex"
cp vendor/game/render-core/types.lsrk "$W/types.lsrk"
cat oracle/vendor/declarations.lsrk >"$W/observer.lsrk"
grep '^const RC_KEYS_FULL:' vendor/game/render-core/keys/builder.lsrk >>"$W/observer.lsrk"
sed -e '/^from "fields.lsrk" import /d' -e '/^@export_abi$/d' \
    vendor/base/{fields,number,text}.lsrk vendor/game/data/{types,text}.lsrk \
    vendor/game/render-core/keys/{tokens,scope}.lsrk oracle/vendor/{prelude,shader}.lsrk >>"$W/observer.lsrk"
python3 - <<'PY' >>"$W/observer.lsrk"
names=['gp_attr_source','gp_attr_result','gp_time_source','gp_time_result','gp_wrong']
for key,b in zip(names,open('oracle/renderer.hex')):
    print('const '+key+': Slice[u8]=b"'+''.join(f'\\x{v:02x}' for v in bytes.fromhex(b))+'"')
PY
cat oracle/renderer.lsrk >>"$W/observer.lsrk"
"$LASER" test "$W/observer.lsrk" --json >"$W/observer.json"
sed -e 's/if timed: total/if not timed: total/' -e 's/if i<enumerants or/if false or/' -e 's/if targeted and/if not targeted and/' \
    "$W/observer.lsrk" >"$W/fault_observer.lsrk"
if "$LASER" test "$W/fault_observer.lsrk" --json >"$W/fault-observer.json"; then exit 1; fi
