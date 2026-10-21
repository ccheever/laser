#!/usr/bin/env python3
"""Secondary post-hoc grading audit of unchanged saved repairs; no model calls."""
# @ref LLP 0001.016#7-consolidated-experiments-and-acceptance — preserve the original trial evidence and label corrected grading separately.
import argparse
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import time
import traceback

from fixtures import BY_NAME, TASKS
from support import digest, hashes, private_grade


def tree_hashes(directory):
    return {str(path.relative_to(directory)): digest(path.read_bytes())
            for path in sorted(directory.rglob('*')) if path.is_file()}


def summary(rows, grade_key):
    return {arm: {'trials': sum(row['arm'] == arm for row in rows),
                  'held_out_passes': sum(row['arm'] == arm and row.get(grade_key) is True for row in rows),
                  'false_success_claims': sum(row['arm'] == arm and row.get('original_claimed_complete') is True and
                                              row.get(grade_key) is False for row in rows),
                  'unavailable_grades': sum(row['arm'] == arm and row.get(grade_key) is None for row in rows)}
            for arm in ('baseline', 'candidate')}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--trials', type=Path, required=True, help='original completed 24-trial directory (read only)')
    parser.add_argument('--original-source', type=Path, required=True, help='frozen source used for the original trials')
    parser.add_argument('--output', type=Path, required=True, help='new secondary-audit directory')
    args = parser.parse_args()
    trials = args.trials.resolve()
    original_source = args.original_source.resolve()
    original_source_argument = original_source
    if not (original_source / 'grader.py').is_file() and (original_source / 'agent' / 'grader.py').is_file():
        original_source = original_source / 'agent'
    output = args.output.resolve()
    if not args.output.is_absolute():
        parser.error('output must be an absolute NEW directory')
    if output == trials or trials in output.parents or output == original_source_argument or original_source_argument in output.parents:
        parser.error('secondary output must be outside the original trials and frozen source')
    if not trials.is_dir() or not original_source.is_dir():
        parser.error('original trials and source directories must exist')
    manifest_path = trials / 'manifest.json'
    manifest = json.loads(manifest_path.read_text())
    originals = manifest.get('trials', [])
    expected = {(task.name, arm) for task in TASKS for arm in ('baseline', 'candidate')}
    actual = [(row.get('task'), row.get('arm')) for row in originals]
    if len(actual) != 24 or set(actual) != expected:
        parser.error('original manifest must contain exactly one of every task/arm pair (24 records)')
    original_grader_hash = digest((original_source / 'grader.py').read_bytes())
    if manifest.get('source_sha256', {}).get('grader.py') != original_grader_hash:
        parser.error('frozen original grader hash does not match the original manifest')
    current = hashes()
    if current.get('fixtures.py') != manifest.get('source_sha256', {}).get('fixtures.py'):
        parser.error('task fixtures changed; this audit only permits the targeted grader correction')
    try:
        output.mkdir(parents=True, exist_ok=False)
    except FileExistsError:
        parser.error('output exists; preserve earlier audit evidence')
    original_hashes = tree_hashes(trials)
    frozen_hashes = tree_hashes(original_source)
    started = time.perf_counter_ns()
    report = {'experiment': 'LLP 0001.016 A secondary grading audit', 'schema': 1,
              'secondary_posthoc_audit': True, 'model_calls': 0, 'runner_pid': os.getpid(),
              'started_utc': datetime.now(timezone.utc).isoformat(),
              'reason': 'secondary grader corrections: opaque fresh token inputs and second-operation freshness; published overlapping-submit preservation and same-key callback insertion-order clauses omitted by the original checks',
              'original_trials': str(trials), 'original_frozen_source': str(original_source),
              'original_manifest_sha256': digest(manifest_path.read_bytes()),
              'original_grader_sha256': original_grader_hash, 'corrected_source_sha256': current,
              'original_source_hashes': frozen_hashes, 'original_artifact_hashes': original_hashes,
              'original_primary_aggregate': manifest.get('aggregate'), 'cases': []}

    def persist():
        staging = output / '.audit.next.json'
        staging.write_text(json.dumps(report, indent=2, sort_keys=True) + '\n')
        staging.replace(output / 'audit.json')

    persist()
    for original in sorted(originals, key=lambda row: (row['task'], row['arm'])):
        task, arm = original['task'], original['arm']
        name = f'{task}-{arm}'
        source_dir = trials / name
        case_dir = output / name
        case_dir.mkdir()
        case = {'task': task, 'arm': arm, 'original_claimed_complete': original.get('claimed_complete'),
                'old_held_out_passed': original.get('held_out_passed'),
                'original_trial_passed': original.get('passed'), 'new_held_out_passed': None,
                'original_trial_record': original, 'error': None}
        try:
            submitted = (source_dir / 'submitted.py').read_bytes()
            case['submitted_sha256'] = digest(submitted)
            if case['submitted_sha256'] != original.get('submitted_source_sha256'):
                raise ValueError('saved submission differs from original trial hash')
            old_grade_path = source_dir / 'grade.json'
            old_grade = json.loads(old_grade_path.read_text())
            if old_grade.get('passed') != original.get('held_out_passed'):
                raise ValueError('saved original grading disagrees with its trial record')
            case['old_grade_sha256'] = digest(old_grade_path.read_bytes())
            case['old_grade'] = old_grade
            (case_dir / 'old-grade.json').write_bytes(old_grade_path.read_bytes())
            (case_dir / 'submitted.py').write_bytes(submitted)
            grading_started = time.perf_counter_ns()
            new_grade = private_grade(BY_NAME[task], case_dir / 'submitted.py', case_dir)
            case['new_grade'] = new_grade
            case['new_held_out_passed'] = new_grade['passed']
            case['grading_wall_ms'] = (time.perf_counter_ns() - grading_started) / 1e6
            case['grade_changed'] = case['old_held_out_passed'] != case['new_held_out_passed']
            if new_grade['timed_out'] or new_grade['returncode'] != 0 or new_grade['grading'].get('error'):
                raise RuntimeError('corrected grader did not complete normally; see new_grade')
        except Exception:
            case['error'] = traceback.format_exc()
        (case_dir / 'comparison.json').write_text(json.dumps(case, indent=2, sort_keys=True) + '\n')
        report['cases'].append(case)
        persist()
        print(json.dumps({'task': task, 'arm': arm, 'old_grade': case['old_held_out_passed'],
                          'secondary_grade': case['new_held_out_passed'], 'error': case['error'] is not None}), flush=True)
    report['old_grading_summary'] = summary(report['cases'], 'old_held_out_passed')
    report['secondary_grading_summary'] = summary(report['cases'], 'new_held_out_passed')
    report['changed_cases'] = [{'task': case['task'], 'arm': case['arm'], 'old': case['old_held_out_passed'],
                                'secondary': case['new_held_out_passed']} for case in report['cases'] if case.get('grade_changed')]
    report['original_artifacts_unchanged'] = original_hashes == tree_hashes(trials)
    report['frozen_original_source_unchanged'] = frozen_hashes == tree_hashes(original_source)
    report['wall_ms'] = (time.perf_counter_ns() - started) / 1e6
    report['audit_completed'] = (len(report['cases']) == 24 and all(case['error'] is None for case in report['cases']) and
                                 report['original_artifacts_unchanged'] and report['frozen_original_source_unchanged'])
    persist()
    print(json.dumps({'audit_completed': report['audit_completed'], 'changed_cases': report['changed_cases'],
                      'secondary_grading_summary': report['secondary_grading_summary']}, sort_keys=True))
    return 0 if report['audit_completed'] else 1


if __name__ == '__main__':
    raise SystemExit(main())
