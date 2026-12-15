#!/usr/bin/env bash
# Emit either K module using only committed source.
set -euo pipefail
cd "$(dirname "$0")"
# Match exact-num's selection from the unchanged shared text snapshot.
sed -n '/^\/\/ Low word is the scalar/,/^\/\/ Case data/{ /^\/\/ Case data/!p; }' vendor/base/002/text.lsrk
if [[ ${1:-} == schema ]]; then
    cat types.lsrk vendor/num/utf8.lsrk text.lsrk build.lsrk
    exit
fi
# The colour port's one target constant models the Rust min/max tie rule.
case "${SVG_TARGET:-$(clang -dumpmachine)}" in
    x86_64*) cat vendor/color/platform_x86_64.lsrk ;;
    *) cat vendor/color/platform.lsrk ;;
esac
cat vendor/base/libm/{cube,fused,integral,power,roots,trig}.lsrk
cat types.lsrk vendor/num/{records,utf8,decimal,writer,lib,digits,text}.lsrk \
    vendor/color/{types,named,common,syntax,parse}.lsrk text.lsrk generated.lsrk \
    ids.lsrk color.lsrk affine.lsrk view_box.lsrk trig.lsrk transform.lsrk format.lsrk \
    segments.lsrk arc.lsrk path.lsrk geometry.lsrk
