#!/usr/bin/env bash
set -eu
cat vendor/game-data/text.lsrk vendor/core/types.lsrk vendor/math/{types,shader_fns,definitions,turn,scalar,power,mix,vector}.lsrk types.lsrk codec.lsrk math.lsrk config.lsrk rig.lsrk follow.lsrk orbit.lsrk frame.lsrk api.lsrk
