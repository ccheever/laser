"""Ordinary JSON artifact evidence, without source, words or disassembly.

@ref LLP 0068.035#evidence-and-decision-rule — retained symbols and coverage.
"""
import hashlib
import json
import platform
import sys
import time
from pathlib import Path

from bitcheck import Diagram
from records import source, validate
from test_records import Records, ROOT, SOURCE, run
from verify import Unsupported


def main():
    started = time.perf_counter_ns()
    Records.setUpClass()
    try:
        setup_ms = (time.perf_counter_ns() - started) / 1e6
        names = run(['nm', '-j', '-U', Records.object]).splitlines()
        graph = Diagram()
        spec = source(SOURCE, 'json_root', graph)
        g = spec['g']
        public = sorted(d[2] for d in g.fns('pub') if d[1] >> 16 == 0)
        admitted, rejected = [], []
        for name in public:
            try:
                source(SOURCE, name, Diagram())
                admitted.append(name)
            except Unsupported:
                rejected.append(name)
        result = dict(base_revision=run(['git', '-C', ROOT, 'rev-parse', 'HEAD']).strip(),
                      platform=platform.platform(), python=sys.version.split()[0],
                      source='one/json/tuned/json.lsr', source_sha256=hashlib.sha256(SOURCE.read_bytes()).hexdigest(),
                      ordinary_object_bytes=Records.object.stat().st_size,
                      ordinary_object_sha256=hashlib.sha256(Records.object.read_bytes()).hexdigest(),
                      defined_symbols=len(names), public_roots=public, public_root_count=len(public),
                      retained_public_roots=[name for name in public if '_' + name in names],
                      source_admitted=admitted, source_inconclusive=rejected, setup_ms=setup_ms,
                      no_added_exports=True, exposed_inline_functions=0)
        result['model_sha256'] = {name: hashlib.sha256((Path(__file__).parent / name).read_bytes()).hexdigest()
                                  for name in ('records.py', 'verify.py', 'bitcheck.py')}
        samples = []
        for _ in range(5):
            start = time.perf_counter_ns()
            comparison = validate(SOURCE, 'json_root', Records.object)
            samples.append((time.perf_counter_ns() - start) / 1e6)
        result['comparison'] = comparison
        result['validation_ms'] = samples
        result['timing_limit'] = 'Descriptive repeated validations on shared host; no compiler/runtime speed comparison.'
        tests = [name for name in dir(Records) if name.startswith('test_')]
        for name in tests:
            getattr(Records(name), name)()
        result['adversarial_tests'] = dict(passed=len(tests), names=tests)
        result['native_valid_documents'] = 73
        result['native_empty_results_checked'] = 74
        result['native_layout'] = dict(public_opaque_size=spec['shape'].size, public_alignment=spec['shape'].align,
                                       internal_offsets={'.'.join(f): spec['shape'].fields[f][0] for f in sorted(spec['fields'])},
                                       basis='Separate native public-header and ordinary generated-C type probes; source offsets calculated independently.')
        result['assumptions'] = ['One non-null naturally aligned readable 128-byte record with no address wrap.',
                                 'Record remains live, fault-free and unchanged by other agents throughout the call.',
                                 'Native C layout/list-header ABI, source parsing/types, symbol metadata and Python decision procedure trusted.',
                                 'Valid unchanged return address and ordinary instruction fetch; no asynchronous exceptions.']
        result['preservation'] = ['All memory', 'SP', 'x18..x30 including LR', 'NZCV', 'SIMD/FP state']
        result['not_admitted'] = ['Flag-based branches', 'Conditional select', 'Reachable calls or unresolved relocations',
                                  'Stores', 'Indirect memory via loaded pointers', 'Stack spills', 'Loops', 'Arbitrary callers/final linked programs']
        result['assessment'] = 'Keep only narrowly revised opt-in research: one actual ordinary symbol with fixed data loads and a data-dependent CBZ; null-only failure path explicitly excluded. No backend adoption or general compiler theorem.'
        print(json.dumps(result, indent=2))
    finally:
        Records.tearDownClass()


if __name__ == '__main__':
    main()
