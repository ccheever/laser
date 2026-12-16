#!/usr/bin/env bash
set -eu
# Signed-zero ties in game math's min and max follow the pinned Rust target,
# chosen as game/math/build.sh --tie does: x86-64 returns the second operand,
# arm64 combines the signs. The same rule serves the native and wasm builds.
case "$(clang -dumpmachine)" in
    x86_64-*|amd64-*) echo 'const GM_RIGHT_TIE: bool=true' ;;
    arm64-*|aarch64-*) echo 'const GM_RIGHT_TIE: bool=false' ;;
    *) echo "Unverified min/max tie convention for $(clang -dumpmachine)" >&2; exit 1 ;;
esac
# Every file is concatenated into one module. The base files import each
# other by name, so their import lines are dropped from the joined copy.
cat vendor/base/{fields,number}.lsrk | grep -v '^from "'
cat vendor/game-data/{text,digest}.lsrk vendor/core/types.lsrk vendor/core/lens.lsrk vendor/math/{types,shader_fns,definitions,turn,scalar,power,mix,vector}.lsrk types.lsrk codec.lsrk math.lsrk config.lsrk rig.lsrk follow.lsrk orbit.lsrk frame.lsrk shake.lsrk blend.lsrk director.lsrk refusal.lsrk message.lsrk api.lsrk script.lsrk
