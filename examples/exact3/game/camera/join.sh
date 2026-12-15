#!/usr/bin/env bash
set -eu
# Every file is concatenated into one module. The base files import each
# other by name, so their import lines are dropped from the joined copy.
cat vendor/base/{fields,number}.lsrk | grep -v '^from "'
cat vendor/game-data/{text,digest}.lsrk vendor/core/types.lsrk vendor/core/lens.lsrk vendor/math/{types,shader_fns,definitions,turn,scalar,power,mix,vector}.lsrk types.lsrk codec.lsrk math.lsrk config.lsrk rig.lsrk follow.lsrk orbit.lsrk frame.lsrk shake.lsrk blend.lsrk director.lsrk refusal.lsrk message.lsrk api.lsrk script.lsrk
