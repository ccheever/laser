"""Source-derived Python facts and copied inspection, shared by both arms."""
# @ref LLP 0001.016#41-one-semantic-service-including-incomplete-and-running-programs — bounded facts distinguish unknown from omitted.
import ast
import hashlib
import json
import re


FIELDS = ('identities', 'signatures', 'diagnostics')


def revision(source):
    return hashlib.sha256(source.encode()).hexdigest()


def analyze(source, fields=FIELDS):
    """AST syntax/declarations only: no inferred types, effects, or Fire checking."""
    result = {'revision': revision(source)}
    try:
        tree = ast.parse(source)
    except SyntaxError as error:
        result['status'] = 'incomplete'
        if 'identities' in fields:
            result['identities'] = [{'name': match.group(2), 'kind': match.group(1), 'line': index}
                                    for index, line in enumerate(source.splitlines(), 1)
                                    if (match := re.match(r'^\s*(def|class)\s+(\w+)', line))]
        if 'signatures' in fields:
            result['signatures'] = {'status': 'unknown', 'reason': 'syntax_error'}
        if 'diagnostics' in fields:
            result['diagnostics'] = [{'line': error.lineno, 'column': error.offset, 'message': error.msg}]
        return result
    result['status'] = 'parsed'
    definitions = []
    for node in ast.walk(tree):
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
            definitions.append(node)
    definitions.sort(key=lambda node: (node.lineno, node.col_offset))
    if 'identities' in fields:
        result['identities'] = [{'name': node.name, 'kind': 'class' if isinstance(node, ast.ClassDef) else 'def',
                                 'line': node.lineno} for node in definitions]
    if 'signatures' in fields:
        result['signatures'] = {'status': 'known', 'items': [
            {'name': node.name, 'line': node.lineno, 'declaration': source.splitlines()[node.lineno - 1].strip()}
            for node in definitions]}
    if 'diagnostics' in fields:
        result['diagnostics'] = []
    return result


def copied(value, budget=64, depth=4):
    """Bounded primitive projection; unsupported values have explicit unknowns."""
    if depth < 0:
        return {'status': 'unknown', 'reason': 'depth_limit'}
    if value is None or type(value) in (bool, int, float):
        return value
    if type(value) is str:
        if len(value) > 1024:
            return {'status': 'truncated', 'text': value[:1024], 'omitted_characters': len(value) - 1024}
        return value
    if type(value) is bytes:
        return {'bytes_hex': value[:1024].hex(), 'total_bytes': len(value),
                'omitted_bytes': max(0, len(value) - 1024)}
    if type(value) in (tuple, list):
        items = [copied(item, budget, depth - 1) for item in value[:budget]]
        return {'status': 'truncated', 'items': items, 'omitted_items': len(value) - budget} if len(value) > budget else items
    if type(value) is dict:
        if any(type(key) is not str or len(key) > 128 for key in value):
            return {'status': 'unknown', 'reason': 'unsupported_or_overlong_key'}
        items = {key: copied(item, budget, depth - 1) for key, item in list(value.items())[:budget]}
        return {'status': 'truncated', 'items': items, 'omitted_items': len(value) - budget} if len(value) > budget else items
    return {'status': 'unknown', 'reason': 'unsupported_value'}


class Session:
    def __init__(self, source, policy='safe'):
        self.source = source
        self.execution = 1
        self.policy = policy
        self.cache = {}
        self.retained = []

    def query(self, fields=FIELDS):
        key = (revision(self.source), tuple(fields)) if self.policy != 'stale_cache' else ('constant', tuple(fields))
        if key not in self.cache:
            self.cache[key] = analyze(self.source, fields)
        result = json.loads(json.dumps(self.cache[key]))
        if self.policy == 'omit_unknown' and result.get('status') == 'incomplete':
            result.pop('signatures', None)
        return {**result, 'execution': self.execution}

    def edit(self, source):
        self.source = source

    def reset(self):
        self.execution += 1

    def reload(self):
        self.execution += 1

    def mutate(self, expected_revision, expected_execution, source):
        if expected_revision != revision(self.source) or (expected_execution != self.execution and self.policy != 'ignore_execution'):
            return {'accepted': False, 'reason': 'stale_identity'}
        self.source = source
        return {'accepted': True, 'revision': revision(self.source), 'execution': self.execution}

    def inspect(self, target):
        if self.policy == 'retain_target':
            self.retained.append(target)
        return {'revision': revision(self.source), 'execution': self.execution,
                'snapshot': copied(target.values)}


def render(value, arm):
    if arm == 'candidate':
        return json.dumps(value, sort_keys=True, separators=(',', ':'))
    # Standard prepared/debugger-style text, same fields and values. No
    # artificial filler or withheld observations in the competent baseline.
    return '\n'.join(f'{key}: {json.dumps(item, sort_keys=True)}' for key, item in value.items())
