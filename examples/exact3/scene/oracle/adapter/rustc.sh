#!/bin/bash
set -eu
case " $* " in
    *" --crate-name exact_scene "*|*" --crate-name exact_scene_images "*)
        exec "$@" -L "dependency=$TMPDIR" --extern "scene_k=$TMPDIR/libscene_k.rlib";;
    *) exec "$@" -L "dependency=$TMPDIR";;
esac
