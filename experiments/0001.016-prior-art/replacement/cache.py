"""Four independent cache domains with real compiled Python arithmetic artifacts."""
import ast
from dataclasses import dataclass
import gc
import hashlib
import json
import marshal
import time
import weakref


def wire(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":")).encode()


def stamp(value):
    return hashlib.sha256(wire(value)).hexdigest()


@dataclass
class Entry:
    key: str
    value: object
    stored: bytes
    origin: tuple


class Cache:
    def __init__(self, variant):
        self.variant = variant
        self.entries = {}
        self.references = []
        self.recomputed = {kind: 0 for kind in ['interface', 'executable', 'test', 'state']}
        self.reused = dict(self.recomputed)

    def get(self, kind, name, key, origin, compute, serialize=wire):
        previous = self.entries.get((kind, name))
        if previous is not None and previous.key == key:
            self.reused[kind] += 1
            return previous.value
        value = compute()
        entry = Entry(key, value, serialize(value), origin)
        self.entries[kind, name] = entry
        self.references.append(weakref.ref(entry))
        self.recomputed[kind] += 1
        return value

    def inspect(self, name, module, origin):
        interface = module['interface']
        interface_key = stamp(interface if self.variant != 'omit-interface' else 'constant')

        def check():
            return [key for key, invalid in [('input', interface['input'] != 'i32'),
                    ('output', interface['output'] != 'i32'), ('effects', bool(interface['effects']))] if invalid]

        issues = self.get('interface', name, interface_key, origin, check)
        retained = module['retained']
        state_key = stamp([module['schema'], module['layout'], retained]
                          if self.variant != 'omit-state' else [module['schema']])
        admitted = self.get('state', name, state_key, origin,
                            lambda: retained['schema'] == module['schema'] and retained['layout'] == module['layout'])
        if issues:
            return {'check': issues, 'outputs': None, 'execution': None, 'test_pass': None, 'state_admitted': admitted}
        bodies = module['bodies']
        body_dependency = bodies if self.variant != 'omit-body' else 'omitted'
        layout_dependency = module['layout'] if self.variant != 'omit-layout' else 'omitted'
        dispatch_dependency = module['dispatch'] if self.variant != 'omit-dispatch' else 'omitted'
        # @ref LLP 0001.016#46-generated-interfaces-loading-replacement-and-replay — same interface is insufficient for code/test validity.
        executable_key = stamp([interface_key, body_dependency, layout_dependency, dispatch_dependency])

        def compile_body():
            source = bodies[module['dispatch']]
            for field in ['count', 'salt']:
                source = source.replace('state.' + field, 'slots[%d]' % module['layout'].index(field))
            tree = ast.parse(source, mode='eval')
            allowed = (ast.Expression, ast.BinOp, ast.Add, ast.Sub, ast.Mult, ast.UnaryOp, ast.USub,
                       ast.Name, ast.Load, ast.Constant, ast.Subscript)
            if any(not isinstance(node, allowed) for node in ast.walk(tree)):
                raise ValueError('unsupported arithmetic source')
            return source, compile(tree, '<replacement-artifact>', 'eval')

        source, code = self.get('executable', name, executable_key, origin, compile_body,
                                lambda artifact: artifact[0].encode() + marshal.dumps(artifact[1]))
        test_dependency = module['tests'] if self.variant != 'omit-test' else 'omitted'
        test_key = stamp([executable_key, test_dependency, module['initial']])

        def execute_tests():
            slots = [module['initial'][field] for field in module['layout']]
            outputs = [eval(code, {'__builtins__': {}}, {'x': x, 'slots': slots}) for x in module['tests']['inputs']]
            return {'outputs': outputs, 'test_pass': outputs == module['tests']['expected']}

        evidence = self.get('test', name, test_key, origin, execute_tests)
        slots = [module['initial'][field] for field in module['layout']]
        execution = [eval(code, {'__builtins__': {}}, {'x': x, 'slots': slots}) for x in [-5, 23]]
        return {'check': issues, **evidence, 'execution': execution, 'state_admitted': admitted}

    def accounting(self):
        return {'entries': len(self.entries), 'entries_by_domain': {
            kind: sum(k[0] == kind for k in self.entries) for kind in self.recomputed},
            'serialized_artifact_bytes': sum(len(e.stored) for e in self.entries.values()),
            'key_ascii_bytes': sum(len(e.key) for e in self.entries.values()),
            'artifact_sha256': {kind + ':' + name: hashlib.sha256(e.stored).hexdigest()
                                for (kind, name), e in sorted(self.entries.items())},
            'retained_origin_generations': [list(item) for item in sorted({e.origin for e in self.entries.values()})],
            'live_entry_objects': sum(reference() is not None for reference in self.references)}

    def drain(self):
        self.entries.clear()
        gc.collect()
        return self.accounting()


def run(sequences, variant, expected):
    cache = Cache(variant)
    mismatches, observations, cold = [], [], []
    for sequence in sequences:
        # Each sequence is a fresh session; no cross-sequence artifacts are reusable.
        if sequence['sequence']:
            drained = cache.drain()
            if drained['live_entry_objects']:
                raise AssertionError('cache entry leaked across sequence')
        for revision, snapshot in enumerate(sequence['revisions']):
            origin = (sequence['sequence'], revision)
            before_recompute, before_reuse = dict(cache.recomputed), dict(cache.reused)
            wall, cpu = time.perf_counter_ns(), time.process_time_ns()
            answers = {name: cache.inspect(name, module, origin) for name, module in snapshot['modules'].items()}
            cpu_ns, wall_ns = time.process_time_ns() - cpu, time.perf_counter_ns() - wall
            reference = expected[origin]
            for name, answer in answers.items():
                if answer != reference[name]:
                    mismatches.append({'sequence': origin[0], 'revision': revision, 'label': snapshot['label'],
                                       'module': name, 'actual': answer, 'expected': reference[name]})
            observations.append({'sequence': origin[0], 'revision': revision, 'label': snapshot['label'],
                'wall_ns': wall_ns, 'cpu_ns': cpu_ns,
                'recomputed': {k: cache.recomputed[k] - before_recompute[k] for k in before_recompute},
                'reused': {k: cache.reused[k] - before_reuse[k] for k in before_reuse}, **cache.accounting()})
            if variant == 'candidate':
                fresh = Cache('candidate')
                start_wall, start_cpu = time.perf_counter_ns(), time.process_time_ns()
                cold_answers = {name: fresh.inspect(name, module, origin) for name, module in snapshot['modules'].items()}
                cold.append({'wall_ns': time.perf_counter_ns() - start_wall,
                             'cpu_ns': time.process_time_ns() - start_cpu, 'recomputed': fresh.recomputed.copy()})
                if cold_answers != reference:
                    mismatches.append({'sequence': origin[0], 'revision': revision, 'cold_candidate_mismatch': True})
                fresh.drain()
    retained = cache.accounting()
    return {'variant': variant, 'contract_pass': not mismatches, 'mismatch_count': len(mismatches),
            'witnesses': mismatches[:8], 'recomputed': cache.recomputed, 'reused': cache.reused,
            'observations': observations if variant == 'candidate' else [], 'cold': cold,
            'before_drain': retained, 'post_drain': cache.drain()}
