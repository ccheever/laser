#!/usr/bin/env bash
# Negative control. Only this second copy of the generated ABI has a
# selectable early return at every ga_ entry. Successful compilation and
# execution are required before a different observation counts.
set -euo pipefail
D="$S/bypass"
mkdir -p "$D"
export K_BINDINGS="$D/bindings.rs"
python3 - <<'PY'
import os,re
from pathlib import Path
root=Path(os.environ['S'])
source=(root/'abi/audio.rs').read_text()
def instrument(match):
    name=match[1]
    return match[0]+'''
    if let Ok(skip) = std::env::var("AUDIO_BYPASS") {
        if skip == "*" || skip == "'''+name+'''" {return Ok(Default::default());}
    }'''
result,n=re.subn(r'^pub fn (ga_\w+)\(.*\) -> Result<.*> \{',instrument,source,flags=re.M)
assert n>0 and n==source.count('pub fn ga_')
Path(os.environ['K_BINDINGS']).write_text(result)
(root/'bypass/count').write_text(str(n))
PY
RUSTC_BOOTSTRAP=audio_ffi rustc --edition 2021 --crate-type rlib --crate-name audio_ffi -O oracle/adapter/const.rs -L "native=$S" -l static=audio -o "$D/libaudio_ffi.rlib"
deps=(-L "dependency=$D")
for d in "$S/target/debug"/build/*/*/out; do deps+=(-L "dependency=$d"); done
for dep in core data math; do
    deps+=(--extern "exact_game_$dep=$(cat "$S/overlay-$dep.path")")
done
CARGO_PKG_NAME=exact-game-audio rustc --edition 2021 --crate-name exact_game_audio --crate-type rlib \
    -Cdebug-assertions=yes -Coverflow-checks=yes "${deps[@]}" --extern "audio_ffi=$D/libaudio_ffi.rlib" \
    "$S/overlay/game/audio/src/lib.rs" -o "$D/libexact_game_audio.rlib"
rustc --edition 2021 -Cdebug-assertions=yes "${deps[@]}" --extern "exact_game_audio=$D/libexact_game_audio.rlib" \
    "$S/profile.rs" -o "$D/probe"
AUDIO_BYPASS=none "$D/probe" >"$D/normal"
cmp "$D/normal" "$S/stock-debug.profile"
: >"$D/rejected"
for name in ga_facts ga_crossings ga_count; do
    AUDIO_BYPASS="$name" "$D/probe" >"$D/$name"
    if cmp -s "$D/$name" "$D/normal"; then echo "undetected bypass $name" >&2; exit 1; fi
    echo "$name" >>"$D/rejected"
done
# All entries skipped at once. Stop after facts so the deliberate loss
# of the mixer capacity request cannot cause an unrelated panic.
AUDIO_BYPASS='*' "$D/probe" facts >"$D/all"
AUDIO_BYPASS=none "$D/probe" facts >"$D/facts"
if cmp -s "$D/all" "$D/facts"; then echo 'all-entry bypass was undetected' >&2; exit 1; fi
echo all >>"$D/rejected"
