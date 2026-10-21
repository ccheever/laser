"""Private behavioral grading. Never copied into a subject workspace."""
# @ref LLP 0001.016#7-consolidated-experiments-and-acceptance — held-out correctness independent of public tests.
import argparse
import ast
import json
from pathlib import Path
import struct
import sys
import types


def rejected(call):
    try:
        call()
    except ValueError:
        return True
    return False


def grade(name, source):
    checks = []
    def check(label, call):
        try:
            passed = bool(call())
            checks.append({"check": label, "passed": passed})
        except BaseException as error:
            checks.append({"check": label, "passed": False, "error": type(error).__name__ + ": " + str(error)[:200]})
    module = types.ModuleType("submitted_target")
    try:
        tree = ast.parse(source)
        allowed = {"collections", "struct", "math", "typing", "dataclasses", "__future__"}
        forbidden = []
        for node in ast.walk(tree):
            modules = [alias.name for alias in node.names] if isinstance(node, ast.Import) else [node.module or ''] if isinstance(node, ast.ImportFrom) else []
            if any(name.split('.')[0] not in allowed for name in modules):
                forbidden.append(node)
        if forbidden:
            raise ValueError("target uses an out-of-scope import")
        # dataclasses resolves annotation metadata through the defining module.
        sys.modules[module.__name__] = module
        exec(compile(tree, "submitted_target.py", "exec"), module.__dict__)
    except BaseException as error:
        return {"passed": False, "checks": [{"check": "load", "passed": False, "error": str(error)[:200]}]}
    m = module
    if name == "codec_frames":
        for index, items in enumerate(([], [(0, b'')], [(255, bytes(range(256)))], [(2, b'\x00' * 257), (8, b'Z\x00')], [(3, b'x' * 65535)])):
            expected = b''.join(struct.pack('>BH', kind, len(payload)) + payload for kind, payload in items)
            check(f"exact_{index}", lambda items=items, expected=expected: m.encode_frames(items) == expected)
        for value in ([(-1, b'')], [(256, b'a')], [(1, 'a')], [(1, b'a' * 65536)]):
            check("reject_invalid", lambda value=value: rejected(lambda: m.encode_frames(value)))
    elif name == "codec_offsets":
        for offset in (0, 1, 7):
            for payload in (b'', b'\x00\xff', bytes(range(255))):
                blob = b'P' * offset + struct.pack('>BH', 231, len(payload)) + payload + b'TAIL'
                check("exact_offset", lambda blob=blob, offset=offset, payload=payload: m.decode_frame(blob, offset) == (231, payload, offset + 3 + len(payload)))
        for blob, offset in ((b'', 0), (b'\x01\x00', 0), (b'\x01\x00\x04A', 0), (b'xxx\x01\x00\x03A', 3), (b'\x01\x00\x00', -1), (b'\x01\x00\x00', 4)):
            check("reject_truncated", lambda blob=blob, offset=offset: rejected(lambda: m.decode_frame(blob, offset)))
    elif name == "codec_varint":
        for value in (0, 1, 127, 128, 255, 16384, 2**32 + 71, 2**63, 2**64 - 1):
            encoded, rest = [], value
            while rest >= 128:
                encoded.append((rest % 128) | 128); rest //= 128
            encoded.append(rest)
            for offset in (0, 3):
                blob = b'abc'[:offset] + bytes(encoded) + b'\xff'
                check("valid", lambda blob=blob, offset=offset, value=value, n=len(encoded): m.decode_u64(blob, offset) == (value, offset + n))
        for blob in (b'', b'\x80', b'\x80\x00', b'\x81\x00', b'\xff' * 9 + b'\x02', b'\x80' * 10 + b'\x00', b'\x80' * 9 + b'\x00'):
            check("reject_noncanonical", lambda blob=blob: rejected(lambda: m.decode_u64(blob)))
        check("negative_offset", lambda: rejected(lambda: m.decode_u64(b'\x01', -1)))
    elif name == "codec_signed24":
        for value in (-8388608, -8388607, -65536, -1, 0, 1, 65536, 8388607):
            expected = struct.pack('>i', value)[1:]
            check("encode_boundary", lambda value=value, expected=expected: m.encode_i24(value) == expected)
            check("decode_boundary", lambda value=value, expected=expected: m.decode_i24(b'xx' + expected + b'z', 2) == (value, 5))
        for value in (-8388609, 8388608):
            check("range", lambda value=value: rejected(lambda: m.encode_i24(value)))
        for blob, offset in ((b'xx', 0), (b'123', 1), (b'123', -1)):
            check("truncation", lambda blob=blob, offset=offset: rejected(lambda: m.decode_i24(blob, offset)))
    elif name == "callback_replace":
        def replacement():
            registry, seen = m.Registry(), []
            for key, label in (('a', 'old'), ('b', 'b'), ('a', 'new'), ('c', 'c')):
                registry.add(key, lambda v, label=label: seen.append((label, v)))
            registry.emit(17); registry.remove('b'); registry.remove('missing'); registry.emit(18)
            return seen == [('new', 17), ('b', 17), ('c', 17), ('new', 18), ('c', 18)]
        check("replacement_order_progress", replacement)
    elif name == "callback_remove":
        for readd in (False, True):
            def removal(readd=readd):
                registry, seen = m.Registry(), []
                def first(value):
                    seen.append(('a', value))
                    if value == 1:
                        registry.remove('b')
                        if readd: registry.add('b', lambda v: seen.append(('new', v)))
                        registry.add('c', lambda v: seen.append(('c', v)))
                registry.add('a', first); registry.add('b', lambda v: seen.append(('old', v)))
                registry.emit(1); registry.emit(2)
                return seen == [('a', 1), ('a', 2)] + ([('new', 2)] if readd else []) + [('c', 2)]
            check("removed_identity_progress", removal)
        def same_callback_new_identity():
            registry, seen = m.Registry(), []
            def callback(value): seen.append('b')
            def first(value):
                seen.append('a'); registry.remove('b'); registry.add('b', callback)
            registry.add('a', first); registry.add('b', callback); registry.emit(0)
            return seen == ['a']
        check("identity_not_function_equality", same_callback_new_identity)
    elif name == "callback_reset":
        def reset():
            registry, seen = m.Resettable(), []
            def first(value):
                seen.append(('a', value)); registry.reset()
                registry.add('b', lambda v: seen.append(('fresh', v)))
            registry.add('a', first); registry.add('b', lambda v: seen.append(('old', v)))
            registry.emit(5); registry.emit(6); registry.reset(); registry.emit(7)
            return seen == [('a', 5), ('fresh', 6)]
        check("reset_epoch_progress", reset)
        def replacement_order():
            registry, seen = m.Resettable(), []
            for key, label in (('a', 'old_a'), ('b', 'old_b'), ('c', 'c'), ('a', 'new_a'), ('b', 'new_b')):
                registry.add(key, lambda value, label=label: seen.append((label, value)))
            registry.emit(31)
            return seen == [('new_a', 31), ('new_b', 31), ('c', 31)]
        check("same_key_replacement_preserves_insertion_order", replacement_order)
    elif name == "callback_reentrant":
        def fifo():
            seen = []
            def callback(value):
                seen.append(('start', value))
                if value < 3: queue.emit(value + 1)
                seen.append(('end', value))
            queue = m.EventQueue(callback); queue.emit(0)
            return seen == [(phase, value) for value in range(4) for phase in ('start', 'end')]
        def failed_callback():
            seen = []
            def callback(value):
                seen.append(value)
                if value == 1:
                    queue.emit(99); raise ValueError('expected')
            queue = m.EventQueue(callback)
            failed = rejected(lambda: queue.emit(1)); queue.emit(2)
            return failed and seen == [1, 2]
        check("fifo_progress", fifo); check("failure_drain_recovery", failed_callback)
    elif name == "resource_close":
        for close in (False, True):
            def lifecycle(close=close):
                lease = m.Lease(); token = lease.submit(b'\x00hold\xff')
                # Fresh tokens are opaque in this task. An unrelated sentinel
                # exercises wrong-token rejection without requiring arithmetic.
                wrong = object()
                valid = lease.retire(token) is False and lease.complete(wrong) is False
                valid &= lease.retire(wrong) is False and lease.retained_bytes() == 6
                if close: lease.close()
                valid &= lease.retained_bytes() == 6 and lease.complete(token) is True
                valid &= lease.complete(token) is False and lease.retained_bytes() == 6
                valid &= lease.retire(wrong) is False and lease.retained_bytes() == 6
                valid &= lease.deliveries == ([] if close else [b'\x00hold\xff'])
                valid &= lease.retire(token) is True and lease.retained_bytes() == 0
                valid &= lease.retire(token) is False and lease.complete(token) is False
                return valid
            check("close_pending_retire_progress", lifecycle)
        def fresh_operation():
            lease = m.Lease(); old = lease.submit(b'old')
            valid = lease.complete(old) is True and lease.retire(old) is True
            fresh = lease.submit(b'fresh\x00')
            valid &= lease.complete(old) is False and lease.retire(old) is False
            valid &= lease.retained_bytes() == 6 and lease.deliveries == [b'old']
            valid &= lease.retire(fresh) is False and lease.complete(fresh) is True
            valid &= lease.complete(fresh) is False and lease.retire(old) is False
            valid &= lease.retained_bytes() == 6 and lease.deliveries == [b'old', b'fresh\x00']
            valid &= lease.retire(fresh) is True and lease.retained_bytes() == 0
            return valid
        check("fresh_operation_rejects_stale_tokens", fresh_operation)
        def overlapping_submission():
            lease = m.Lease(); payload = b'\x00original\xff'
            token = lease.submit(payload)
            valid = rejected(lambda: lease.submit(b'overlapping replacement'))
            valid &= lease.retained_bytes() == len(payload) and lease.deliveries == []
            valid &= lease.complete(token) is True and lease.deliveries == [payload]
            valid &= lease.retained_bytes() == len(payload) and lease.retire(token) is True
            return valid and lease.retained_bytes() == 0
        check("overlapping_submit_preserves_original_operation", overlapping_submission)
        check("closed_rejects_submit", lambda: closed_submission(m))
    elif name == "resource_generation":
        def generations():
            pool = m.Pool(); old = pool.begin(b'a')
            valid = pool.retire(old) is False and pool.complete(old) is True and pool.complete(old) is False
            valid &= pool.retire(old) is True and pool.retire(old) is False
            fresh = pool.begin(b'b'); valid &= fresh > old
            valid &= pool.complete(old) is False and pool.retire(old) is False and pool.current_payload() == b'b'
            valid &= pool.retire(fresh) is False and pool.complete(fresh) is True and pool.retire(fresh) is True
            return valid and pool.current_payload() is None
        check("generation_fencing_progress", generations)
        check("occupied_refusal", lambda: occupied(m))
    elif name == "resource_refusal":
        for payload in (b'', b'\x00\xff', b'x' * 137):
            def refused(payload=payload):
                owner = m.Owner(payload)
                valid = owner.close(False) is False and owner.close(False) is False
                valid &= owner.read() == payload and owner.retained_bytes() == len(payload) and not owner.closed
                valid &= owner.close(True) is True and owner.retained_bytes() == 0 and owner.closed
                return valid and owner.close(False) is True and rejected(owner.read)
            check("refusal_owner_then_success", refused)
    elif name == "resource_unknown":
        def outcomes():
            client = m.Client(); first = client.submit(13); client.disconnect(first)
            valid = client.outcomes[first] == 'unknown' and client.retry(first) is None and len(client.attempts) == 1
            valid &= client.result(first, True) is True and client.result(first, False) is False
            client.disconnect(first); valid &= client.outcomes[first] == 'committed' and client.retry(first) is None
            second = client.submit(-4); valid &= client.retry(second) is None and client.result(second, False) is True
            third = client.retry(second); valid &= third not in (None, first, second) and client.retry(second) is None
            valid &= client.attempts == [(first, 13), (second, -4), (third, -4)]
            return valid and client.result(999, True) is False and client.outcomes[second] == 'retried'
        check("unknown_no_blind_retry_valid_retry_progress", outcomes)
    else:
        check("known_task", lambda: False)
    return {"passed": bool(checks) and all(row["passed"] for row in checks), "checks": checks}


def closed_submission(module):
    lease = module.Lease(); lease.close()
    return rejected(lambda: lease.submit(b'x'))


def occupied(module):
    pool = module.Pool(); pool.begin(b'x')
    return rejected(lambda: pool.begin(b'y'))


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--task', required=True)
    parser.add_argument('--source', type=Path, required=True)
    args = parser.parse_args()
    print(json.dumps(grade(args.task, args.source.read_text()), sort_keys=True))


if __name__ == '__main__':
    main()
