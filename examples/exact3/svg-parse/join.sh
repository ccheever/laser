#!/usr/bin/env bash
# Emit the K library to stdout using only committed source.
set -euo pipefail
cd "$(dirname "$0")"
cat types.lsrk vendor/num/{records,utf8,decimal,writer,lib,digits,text}.lsrk \
    vendor/color/{types,named,common,syntax,parse}.lsrk text.lsrk generated.lsrk \
    ids.lsrk color.lsrk affine.lsrk view_box.lsrk trig.lsrk transform.lsrk format.lsrk \
    segments.lsrk arc.lsrk path.lsrk geometry.lsrk
