#!/usr/bin/env bash
set -eu
python3 oracle/join.py
cat oracle/{state,observe_vectors,session_vectors,private,limits,cache_limits,callbacks,ownership}.lsrk >> mutant.lsrk
python3 oracle/wasm.py mutant.lsrk
