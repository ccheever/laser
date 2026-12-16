#!/usr/bin/env bash
set -eu
for f in "$@"; do
    cmd='python3 oracle/mutate.py'
    rm -f "$CC_WORK/$f.tsv"
    limit=8
    case "$f" in grid.lsrk|sources.lsrk|build.lsrk|launch.lsrk|examples.lsrk|option.lsrk|judge.lsrk|verdict.lsrk|phases.lsrk|rows.lsrk) limit=40 ;; esac
    kmutate "$f" --root . --jobs 2 --max "$limit" --out "$CC_WORK/$f.tsv" --fast "$cmd $f --fast" --run "$cmd $f" || {
        test -s "$CC_WORK/$f.tsv" || exit 1
        grep -q SURVIVED "$CC_WORK/$f.tsv" || exit 1
    }
done
