#!/usr/bin/env python3
"""Public source/debug helpers. Copied unmodified into each trial workspace."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys

from semantic import FIELDS, Session, analyze, copied, render, revision


def observe(workspace, test=False):
    argv = [sys.executable, '-B', str(workspace / 'test_public.py')]
    if not test:
        argv.append('--observe')
    process = subprocess.Popen(argv, cwd=workspace, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    try:
        stdout, stderr = process.communicate(timeout=8)
        timed_out = False
    except subprocess.TimeoutExpired:
        process.kill()
        stdout, stderr = process.communicate()
        timed_out = True
    value = {'pid': process.pid, 'returncode': process.returncode, 'timed_out': timed_out,
             'stdout': stdout.decode(errors='replace')[:16000], 'stderr': stderr.decode(errors='replace')[:16000]}
    if not test:
        try:
            value['observation'] = copied(json.loads(value['stdout']))
        except (ValueError, TypeError):
            value['observation'] = {'status': 'unknown', 'reason': 'observation_did_not_complete'}
    with (workspace / '.helper-events.jsonl').open('a') as stream:
        stream.write(json.dumps({'event': 'public_test_child', **value}) + '\n')
    return value


def context(workspace):
    source = (workspace / 'target.py').read_text()
    return {'query': analyze(source), 'inspection': observe(workspace),
            'scope': 'Python AST syntax and declarations; public observation, no type/effect inference'}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('command', choices=('context', 'query', 'inspect', 'test', 'reset', 'reload', 'apply'))
    parser.add_argument('--fields', default=','.join(FIELDS))
    parser.add_argument('--revision')
    parser.add_argument('--execution', type=int)
    parser.add_argument('--source-file', type=Path)
    args = parser.parse_args()
    workspace = Path.cwd()
    arm = json.loads((workspace / 'arm.json').read_text())['arm']
    target = workspace / 'target.py'
    statepath = workspace / '.query-session.json'
    execution = json.loads(statepath.read_text())['execution'] if statepath.exists() else 1
    session = Session(target.read_text())
    session.execution = execution
    if args.command == 'context':
        value = context(workspace)
    elif args.command == 'query':
        fields = tuple(args.fields.split(','))
        if any(field not in FIELDS for field in fields):
            parser.error('unknown query field')
        value = session.query(fields)
    elif args.command in ('inspect', 'test'):
        value = observe(workspace, test=args.command == 'test')
    elif args.command in ('reset', 'reload'):
        getattr(session, args.command)()
        value = {'execution': session.execution, 'revision': revision(session.source)}
    else:
        if args.revision is None or args.execution is None or args.source_file is None:
            parser.error('apply requires revision, execution, and source-file')
        source_path = args.source_file.resolve()
        if source_path.parent != workspace.resolve():
            parser.error('replacement source must be in the trial workspace')
        value = session.mutate(args.revision, args.execution, source_path.read_text())
        if value['accepted']:
            target.write_text(session.source)
    statepath.write_text(json.dumps({'execution': session.execution}))
    print(render(value, arm))


if __name__ == '__main__':
    main()
