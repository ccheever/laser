#!/usr/bin/env bash
set -eu
cat vendor/game-data/{text,digest}.lsrk vendor/core/types.lsrk vendor/core/lens.lsrk vendor/math/{types,shader_fns,definitions,turn,scalar,power,mix,vector}.lsrk types.lsrk codec.lsrk math.lsrk config.lsrk rig.lsrk follow.lsrk orbit.lsrk frame.lsrk shake.lsrk blend.lsrk director.lsrk refusal.lsrk api.lsrk script.lsrk
