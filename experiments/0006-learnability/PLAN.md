# Language learnability pilot

Date: 2026-10-20 (America/Los_Angeles). Status: exploratory, frozen before subject trials.

[confirmed] ccheever requested experiments informing LLPs 0006.029 and
0006.036–0006.040 on 2026-10-20. This directory contains bounded research
instruments, not a Laser implementation, a new repository gate, or a training
system. Existing model access is used; no model training is claimed.

## Questions and units

| Study | Matched tasks | Arms | Primary question |
|---|---:|---|---|
| Semantics | 8 | familiar baseline, worked traces, unfamiliar encoding, reordered context | Can examples or representation improve execution prediction and bounded repair? |
| Boundaries | 6 | full context, curated local context, explicit roles | Can local context preserve accuracy, and do explicit distinctions help generation? |
| Construction | 6 | whole candidates, checked edit batches | Does checker feedback support progress within a bounded interactive loop? |

There are 62 task/arm cases per model and two model families: 124 trials.
Semantics includes six state/output predictions and two finite candidate
selections; these are not unrestricted software-writing tasks. Boundary cases
use a finite safe expression language. Construction is a small typed-tree
surrogate; it cannot establish Laser compiler performance or real editor UX.

The exact task descriptions, hypotheses, controls and independent oracles live
in each study's README and Python source. Source hashes and all first prompts
are recorded before subject calls. No task or grading change is made after
seeing subject answers without preserving and labeling the original cohort.

## Subjects and protocol

Target subjects are `claude-fable-5-1` and `grok-4.7`, each with low reasoning
effort, through locally installed authenticated CLIs. A non-task JSON readiness
probe establishes availability and output parsing before freezing the cohort.
Unavailable targets may be replaced before the cohort is frozen, never because
of task performance. The run records the requested and reported model IDs and
CLI versions. Providers' effort settings are not assumed equivalent.

Each trial starts a fresh conversation in a temporary directory with built-in
tools disabled. Prompts contain all allowed facts; hidden grading fixtures and
other cases are never sent. Raw CLI events, final answers, prompts, invocation,
usage when reported, PID/process group, completion status and elapsed time are
preserved. Any reported tool use invalidates the trial; it is not silently
rerun. The harness evaluates bounded data/ASTs, never generated source code.

Trials are ordered with fixed seed 20261020, balanced across families. At most
two subject calls per family run concurrently. Time limits are 180 seconds per
trial, including up to three calls for either construction arm. A malformed
one-shot answer fails; a construction answer may receive public checker
feedback within the same fixed turn/time budget. No private behavioral grade
is exposed during feedback. A statically complete construction ends the trial,
even when the private oracle later fails it. Partial progress is recorded but
never counted as successful task completion. No outcome-dependent retries.

Timeouts and provider errors remain in the intention-to-run denominator.
Provider errors are also tabulated separately. Within each model, comparisons
pair task identities, not tokens or individual test inputs. Report raw counts,
wins/losses/ties and latency distributions; this small exploratory sample does
not justify a population effect or selecting a language syntax winner.
Latency includes CLI startup and remote service time. First accepted edit and
final completion are distinct; local checker timings exclude model latency.

## Independent mechanism checks

Before model trials, execute positive controls and independently specified
negative controls for each grader. Separately compile Rust programs comparing
ordinary values, field labels, nominal domain types and explicit conversion
boundaries. Check same-domain swaps and stale versions as expected escapes.
Separately exercise the construction state machine for atomic rollback,
revisions, holes, resource availability and stale evidence. Measure its warm
latency with recorded repetitions; do not extrapolate to a full compiler.

## Interpretation and remaining work

[inferred] These studies can eliminate broken instruments and expose narrow
advantages or costs worth a larger experiment. Prompt-time teaching is not
learning in weights. Encoding comparisons confound syntax with familiarity;
they cannot identify an optimal tokenizer or prove compression of semantics.
No equal-compute training, held-out repository maintenance, durable memory,
real compiler integration, or user study is run in this pilot. Those remain
explicit follow-ups in the six Draft LLPs.

Implementation and results receive independent, mutually blind Grok 4.7 and
Codex gpt-6.1-sol reviews on a frozen source snapshot. Review findings and
dispositions are retained. This is experiment-specific validation, not a new
mandatory process for the repository.
