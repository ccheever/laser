cat vendor/unit/lib.lsrk vendor/base/libm/roots.lsrk model.lsrk geometry.lsrk edge.lsrk mask.lsrk spans.lsrk polygon.lsrk lib.lsrk > "$d/library.lsrk"
cat "$d/library.lsrk" exclusions.lsrk > "$d/shapes.lsrk"
