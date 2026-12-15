#!/bin/bash
set -eu
if [[ "$*" == *"--crate-name build_script_build "* && ( "$CARGO_PKG_NAME" = exact-scene || "$CARGO_PKG_NAME" = exact-scene-images || "$CARGO_PKG_NAME" = exact-core-plan ) ]]; then
    exec "$@" -L "dependency=$TMPDIR" --extern "scene_k=$TMPDIR/libscene_k.rlib"
fi
case " $* " in
    *" --crate-name kotlin_layout "*|*" --crate-name exact_scene "*|*" --crate-name exact_scene_images "*)
        exec "$@" -L "dependency=$TMPDIR" --extern "scene_k=$TMPDIR/libscene_k.rlib";;
    *) exec "$@" -L "dependency=$TMPDIR";;
esac
