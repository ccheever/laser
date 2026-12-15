#!/bin/bash
source "$LANE_ROOT/lane-env.sh"
set -eu
case " $* " in
    *" --crate-name exact_scene "*|*" --crate-name exact_scene_images "*)
        exec "$@" -L "dependency=$LANE_ROOT/scratch" --extern "scene_k=$LANE_ROOT/scratch/libscene_k.rlib";;
    *) exec "$@" -L "dependency=$LANE_ROOT/scratch";;
esac
