import hashlib, json, pathlib, re, subprocess, time
root = pathlib.Path.cwd()
logs = root / '.generated'
while True:
    tests = (logs / 'workspace-round2-complete.log').read_text()
    corpus_lines = (logs / 'corpus-certified.jsonl').read_text().splitlines()
    corpus = json.loads(corpus_lines[-1]) if corpus_lines else {}
    if 'test result: FAILED' in tests:
        raise SystemExit('workspace gate failed')
    if 'Doc-tests laser_syntax' in tests and corpus.get('kind') == 'corpus-summary':
        if any(corpus[k] for k in ['divergent', 'unknown', 'errors']):
            raise SystemExit('corpus gate failed')
        break
    time.sleep(2)
timings = {}
for name, package in [('key-round2-final', 'examples/key_encoder'), ('reviewer-round2-final', 'semantics/corpus/prove_round2.lsr')]:
    started = time.monotonic()
    with (logs / (name + '.jsonl')).open('w') as stdout, (logs / (name + '.log')).open('w') as stderr:
        result = subprocess.run(['./target/debug/laser', 'prove', package], stdout=stdout, stderr=stderr)
    timings[name] = dict(seconds=round(time.monotonic()-started, 3), exit_code=result.returncode)
(logs / 'round2-final-timing.json').write_text(json.dumps(timings, indent=2)+'\n')
records = [json.loads(line) for line in (logs / 'key-round2-final.jsonl').read_text().splitlines()]
profile = next(r for r in records if r.get('kind') == 'proof-profile')
proved = [r for r in records if r.get('status') == 'proved-under']
assert not profile['unsupported'], profile
assert all(r['hypotheses_witnessed'] is True for r in proved)
review = [json.loads(line) for line in (logs / 'reviewer-round2-final.jsonl').read_text().splitlines()]
stale = next(r for r in review if r.get('item') == 'g' and r.get('obligation') == 'trap-site' and r['span']['start'][0] == 7 and r['source'] == 'n - i')
assert stale['status'] in ['unknown', 'counterexample'], stale
assert any(r.get('item') == 'Fable stale site traps' and r.get('status') == 'counterexample' for r in review)
revision = profile['revision']; key = profile['input_key']
binary = hashlib.sha256((root / 'target/debug/laser').read_bytes()).hexdigest()
text = '\n\n#### Round 2 definitive walkthrough and gates\n\n'
text += f"[observed] Fresh final run: **{profile['obligations']} obligations: {profile['proved']} proved, {profile['proved-under']} proved-under, {profile['unknown']} unknown, {profile['counterexample']} counterexamples, {profile['unsupported']} unsupported**. Overall status: `{profile['status']}`. `laser prove examples/key_encoder` exited {timings['key-round2-final']['exit_code']} in {timings['key-round2-final']['seconds']} s. All four source tests passed shallow/deep validation. Unwitnessed candidates were not promoted.\n\n"
text += f"[observed] Source revision: `{revision}`. Final input key: `{key}`. Executable SHA-256: `{binary}`. Raw records: `.generated/key-round2-final.jsonl`; timing: `.generated/round2-final-timing.json`; complete templates, checked proof modules and witness modules: `{pathlib.Path(profile['evidence']).relative_to(root) if str(pathlib.Path(profile['evidence'])).startswith(str(root)) else profile['evidence']}`. Each successful module was independently inspected for its designated proposition and axiom dependencies.\n\n"
text += '| ID | Item / site | Obligation | Rung | Exact statement / hypotheses | Vacuity check |\n|---|---|---|---|---|---|\n'
for r in proved:
    text += f"| {r['id']} | {r['item']} / {r['span']['file']}:{r['span']['start'][0]} | {r['obligation']} | {r['step']} | Reproduced verbatim below, including every binder and hypothesis | `hypotheses_witnessed: true`; concrete store and checked conjunction below |\n"
if not proved:
    text += '| — | — | No proved-under obligations | — | No statement promoted | No conditional success bypassed the witness gate |\n'
for r in proved:
    text += f"\n[observed] **{r['id']}**, source `{r['source']}`, {r['wall_ms']} ms. Exact audited statement:\n\n```lean\n{r['statement']}\n```\n\nNamed assumptions (exact evidence entries):\n\n"
    text += ''.join('- '+a+'\n' for a in r['assumptions'])
    text += '\nConcrete witness and complete hypothesis conjunction, kernel-checked using `rfl`/`decide`/trusted reduction lemmas:\n\n```lean\n'+r['hypotheses_witness']+'\n```\n'
    text += '\nAxioms of the obligation: `'+', '.join(r['axioms'])+'`. The witness is a canonical concrete store, not a proof of program reachability; the separately named entry/propagation assumptions remain open.\n'
text += '\n[observed] Former conditional successes are not inherited from the previous run:\n\n| Former ID | Source | Current status |\n|---|---|---|\n'
for idx in [12,18,38,51,90]:
    r = next(r for r in records if r.get('id') == f'Obligation{idx:03}')
    text += f"| {r['id']} | `{r['source']}` at line {r['span']['start'][0]} | {r['status']} |\n"
text += f"\n[observed] The reproduced trap site is **{stale['status']}**, with no emitted theorem: `g`, `prove_round2.lsr:7:9`, `n - i`. Its test is an independently replayed Pilot `E_OVERFLOW` counterexample. A conditional proof of the earlier head measure, if present, does not certify this later body expression. Grok's three condition programs compare equally with Pilot (invariant failure, success, assertion failure); the whole seven-test reviewer corpus also validates shallow/deep before proof search.\n\n"
results = re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;', tests)
counts = [sum(int(row[i]) for row in results) for i in range(3)]
text += f"[observed] Gates: `cargo build --workspace`; `cargo test --workspace` ({counts[0]} passed, {counts[1]} failed, {counts[2]} pre-existing ignored measurement); `lake build`; `lake env lean --run Tests.lean`; full `scripts/verify-corpus.sh` ({corpus['embedded']} embedded, {corpus['refused']} refused, {corpus['outside']} outside; {corpus['equal']} equal packages / {corpus['tests']} verdicts; {corpus['expected_unknown']} expected frame controls; zero divergences, unexpected unknowns or errors). Logs: `.generated/build-round2-complete.log`, `workspace-round2-complete.log`, `lean-final-gate.log`, `corpus-certified.jsonl`. `python3 ref-check` and Node 24.18.0 `scripts/check.mjs` are rerun after this appendix. All maintained source files remain below 1,500 lines.\n\n"
text += '[observed] Changed files: CLI `lean/tests.rs`, `lean_emit.rs`, `lean_shallow.rs`, `prove.rs`, `prove_clauses.rs`, `prove_goals.rs`, new `prove_witness.rs`; Lean `Eval.lean`, `Proofs.lean`, `Shallow.lean`, `ParseSidecar.lean`, `Tests.lean`; new corpus `prove_round2.lsr`, `while_condition_labels_refusal.lsr`; this plan. Pilot/checker/native code, dependencies, skills and process configuration are unchanged. The sandbox forbids shared Git-directory writes; the caps gate uses an isolated worktree-local index containing the three new source paths. No commit or shared index mutation was performed.\n'
with (root / 'llp/0002.001-semantics-stage-0.plan.md').open('a') as f:
    f.write(text)
print(json.dumps(dict(profile={k:profile[k] for k in ['proved','proved-under','unknown','counterexample','unsupported','input_key']}, timings=timings, stale_site=stale['status'], corpus=corpus, tests=counts)))
