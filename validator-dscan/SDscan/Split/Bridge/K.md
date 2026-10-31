# Slice K: generic replay principle

[observed] Work began on 2026-10-31 at 17:32 UTC in `sc-dscan-K`.
Only new files under `SDscan/Split/Bridge/` are in scope. No commit is made.

[observed] `RESPLIT.md`, `SPLIT.md`, the frozen `Statements.lean`, Helper's
`Trace.lean` (including `trace_of_gate`) and `Bridge.lean` were read.
`llp-orient` found an empty foundation and Draft root/current documents.
Governing context: LLP 0002.003 §3.1, §3.3 and §3.4, and LLP 0002.003.001
§7.11–§7.13. The actual encoded path and its policy must compose together.
No LLP change or hand-off is needed for this proof of an existing interface.

[inferred] `LocalReplay` has sufficient progress and continuation fields:
positive consumed-source length strictly decreases the suffix length, and
the restored relation is indexed by the enlarged actual source prefix.
The target segment itself may be empty.

[observed] `Replay.lean` adds reusable `EncodedPath.nil`,
`EncodedPath.append` and `LocalReplay.finish`. The latter starts at any
related consumed-prefix boundary; `replay_principle` starts at the empty
prefix. Append uses existing `Word.decodes_append`, `Word.inCode_append`,
`Word.execute_append` and `Bridge.policy_append`, without a whole row proof
import. The induction pattern follows Helper's contextual trace and append
machinery without importing its specialized row traversal.

[observed] Slice K is closed: `SDscan.Split.Bridge.replay_principle :
SDscan.Split.Bridge.ReplayPrinciple` builds against the unchanged frozen
statement. `#print axioms` for `EncodedPath.append`, `LocalReplay.finish`
and `replay_principle` reports exactly `[propext, Quot.sound]`. There are
no open goals or additional hypotheses. This closes the generic principle
only; the image-specific stage bridge remains other slices' work.

[observed] The successful build exited 0 in 3.9 seconds, peak RSS 3.10 GB,
with 8,897 cached/build jobs reported. Only the requested new module was
compiled. From `validator-dscan/`, the exact command was:

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/K-replay-02.log lake build SDscan.Split.Bridge.Replay
```

[observed] The first development build, with the same command and log
`raw/K-replay-01.log`, failed because `prefix` is a reserved Lean token.
Renaming that local binder to `doneHead` gave the successful build above.
The final source contains no admissions or decision oracles.

[observed] `npm run check` exited 0: all budgets passed, 22/22 caps tests,
issue formatting passed, 130 LLP documents / 9,094 references, zero errors
and zero unchecked. It took 5.72 seconds; output is in
`validator-dscan/raw/K-npm-check.log`. The scoped isolated-index setup
from `RESPLIT.md` was used so caps fixtures kept their own Git indexes.
Exact setup and invocation, from the repository root:

```sh
task_git_dir=$(mktemp -d /private/tmp/sc-dscan-K-git.XXXXXX)
cat > "$task_git_dir/git" <<'SH'
#!/bin/sh
if [ "$(pwd -P)" = "/Users/ccheever/projects/laser-lanes/sc-dscan-K" ]; then
  GIT_INDEX_FILE="/Users/ccheever/projects/laser-lanes/sc-dscan-K/validator-dscan/raw/K-check-index" \
  GIT_OBJECT_DIRECTORY="/Users/ccheever/projects/laser-lanes/sc-dscan-K/validator-dscan/raw/K-check-objects" \
  GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects \
  exec /usr/bin/git "$@"
else
  exec /usr/bin/git "$@"
fi
SH
chmod +x "$task_git_dir/git"
printf '%s\n' "$task_git_dir" > validator-dscan/raw/K-check-shim-path.log
(
  export GIT_INDEX_FILE="$PWD/validator-dscan/raw/K-check-index"
  export GIT_OBJECT_DIRECTORY="$PWD/validator-dscan/raw/K-check-objects"
  export GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects
  mkdir -p "$GIT_OBJECT_DIRECTORY"
  git read-tree HEAD
  git add -- validator-dscan/SDscan/Split/Bridge/Replay.lean validator-dscan/SDscan/Split/Bridge/K.md
  git diff --cached --check
)
env -u GIT_INDEX_FILE -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES PATH="$task_git_dir:$PATH" npm run check > validator-dscan/raw/K-npm-check.log 2>&1
```

[observed] After completing this note, the isolated index is refreshed and
the gate and whitespace checks are rerun with:

```sh
task_git_dir=$(cat validator-dscan/raw/K-check-shim-path.log)
PATH="$task_git_dir:$PATH" git add -- validator-dscan/SDscan/Split/Bridge/Replay.lean validator-dscan/SDscan/Split/Bridge/K.md
env -u GIT_INDEX_FILE -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES PATH="$task_git_dir:$PATH" npm run check > validator-dscan/raw/K-npm-check-final.log 2>&1
PATH="$task_git_dir:$PATH" git diff --check
PATH="$task_git_dir:$PATH" git diff --cached --check
PATH="$task_git_dir:$PATH" git diff --cached --name-status
```

[observed] Frozen SHA-256 values remain unchanged:

```text
Rows.lean              8b6f6707c5cb7f0e61019862733197f966cb9407b51af099e8d28cc5f75dce9a
Assembly.lean          8e37017311f88c980d4ed9233b118ad53a4b5cf92722331f3d99e7c3e37f9189
Bridge/Statements.lean e01d9498d1210125e653597cc53174b46b7499db332af2f5b30409d9bae0ef16
real Git index         ddb0165f6b5515fd0f185c3a297fc2f3efa561674a1e919ccc71431566c2b4fb
```

[observed] Time spent: approximately four minutes, including orientation,
proof, guarded builds and repository validation. Only `Replay.lean` and
this note are deliverables. No existing row, image, assembly or statement
file was edited. No commit, stash, agent, clone, network or remote command
was used. The orchestrator owns committing and integration.
