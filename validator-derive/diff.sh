#!/bin/sh
# [inferred] D1 differential: reference vs block model on tracked JSON files of
# at most 256 KiB plus generated cases, the obligation checks, and the reference
# vs the index-only stage-1 words assembled from showcase/json/proto/stage1.s.
# Run from validator-derive/. Outputs go under .lake/ (ignored).
set -eu
lake build
root=$(git rev-parse --show-toplevel)
git -C "$root" ls-files '*.json' '*.jsonl' | while IFS= read -r f; do
  if [ "$(wc -c < "$root/$f" | tr -d ' ')" -le 262144 ]; then echo "$root/$f"; fi
done > .lake/corpus.txt
clang -O2 -Wall -o .lake/words-index words/words_index.c "$root/showcase/json/proto/stage1.s"
./.lake/build/bin/derive-diff --list .lake/corpus.txt --dump .lake/cases.bin
./.lake/words-index .lake/cases.bin > .lake/words.txt
./.lake/build/bin/derive-diff --list .lake/corpus.txt --words .lake/words.txt
