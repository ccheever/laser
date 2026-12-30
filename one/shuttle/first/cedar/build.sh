#!/bin/sh
# sh build.sh [FILE] builds the release library from shuttle.lsr: shuttle.dylib beside it, or FILE.
set -eu
here=$(cd "$(dirname "$0")" && pwd -P)
out=${1:-$here/shuttle.dylib}
laser=${LASER:-$here/r/laser.py}
[ -n "${LASER:-}" ] || [ -f "$laser" ] || laser=$here/../r/laser.py
new=$(mktemp -d "$here/.build.XXXXXX")
trap 'rm -rf "$new"' EXIT
LASER_CACHE=${LASER_CACHE:-$new}
LASER_TURNS=1                                       # each loop ships as it was written and proved
export LASER_CACHE LASER_TURNS

# --allow none: no C, instructions by hand, devices, randomness or second bodies, which nobody proves.
(cd "$here" && python3 -B "$laser" build shuttle.lsr --allow none -o "$new/laser.c")

# Laser takes a length as a size_t, so it reads all 64 bits of the register. SPEC.md has a uint32_t,
# and then the upper half may hold anything. So each length in a parameter list gets the type of SPEC.md.
sed '/ DOOR(/s/size_t n_/uint32_t n_/g' "$new/laser.c" > "$new/shuttle.c"

# The interface of SPEC.md. Clang refuses the library if it has any other: A96_u8 is a u8[96] of Laser.
cat >> "$new/shuttle.c" <<'END'
#define IS(NAME, ...) _Static_assert(__builtin_types_compatible_p(__typeof__(NAME), __VA_ARGS__), #NAME " is not as in SPEC.md")
IS(ds_set, int32_t(A96_u8 *, const uint8_t *, uint32_t));
IS(ds_pull, int32_t(A96_u8 *, const uint8_t *, uint32_t, uint8_t *, uint32_t));
IS(ds_dip, int32_t(A96_u8 *, uint16_t));
_Static_assert(sizeof(A96_u8) == 96 && _Alignof(A96_u8) == 1, "the state is 96 bytes anywhere");
END

# The flags are those of laser.py for a library.
clang -O3 -w -fno-strict-aliasing -ffp-contract=off -fno-stack-protector -fPIC -shared \
    -install_name shuttle.dylib -o "$new/shuttle.dylib" "$new/shuttle.c"
mv "$new/shuttle.dylib" "$out"
