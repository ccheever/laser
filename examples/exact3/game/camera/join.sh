#!/usr/bin/env bash
set -eu
cat vendor/game-data/text.lsrk vendor/core/types.lsrk vendor/math/{types,shader_fns,definitions,turn,scalar,power,mix,vector}.lsrk types.lsrk math.lsrk
