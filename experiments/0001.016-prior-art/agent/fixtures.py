"""Frozen public repair fixtures. Private grading and repairs live elsewhere."""
# @ref LLP 0001.016#7-consolidated-experiments-and-acceptance — matched source, requirements, and public tests.
from dataclasses import dataclass
from textwrap import dedent


@dataclass(frozen=True)
class Task:
    name: str
    category: str
    requirement: str
    source: str
    public: str


def task(name, category, requirement, source, observe, expected):
    public = "import json\nimport sys\nimport target\n\n" + dedent(observe).strip() + "\n\n"
    public += "if __name__ == '__main__':\n    value = observe()\n"
    public += "    if '--observe' in sys.argv:\n        print(json.dumps(value, sort_keys=True))\n"
    public += "    else:\n        assert value == " + repr(expected) + ", value\n        print('public tests passed')\n"
    return Task(name, category, requirement, dedent(source).lstrip(), public)


TASKS = [
    task("codec_frames", "codec",
         "Repair encode_frames(items). Each (kind, payload) produces one kind byte, a two-byte unsigned BIG-endian byte length, then all raw payload bytes. Preserve order, binary bytes and trailing zeros. kind is an integer 0..255; payload is bytes of length <=65535. Invalid input raises ValueError; empty input encodes as empty bytes.",
         '''
         def encode_frames(items):
             output = bytearray()
             for kind, payload in items:
                 if not isinstance(kind, int) or not 0 <= kind <= 255:
                     raise ValueError('kind')
                 if not isinstance(payload, bytes) or len(payload) > 65535:
                     raise ValueError('payload')
                 size = len(payload.rstrip(b'\\x00'))
                 output.append(kind)
                 output.extend(size.to_bytes(2, 'little'))
                 output.extend(payload)
             return bytes(output)
         ''',
         '''
         def observe():
             return target.encode_frames([(7, b'A\\x00')]).hex()
         ''', "0700024100"),
    task("codec_offsets", "codec",
         "Repair decode_frame(blob, offset=0), which decodes exactly one kind/u16 big-endian length/raw-byte frame. Return (kind, payload, absolute next offset). Prefix and trailing bytes are allowed. Negative/out-of-range offsets and incomplete headers or payloads raise ValueError without silently accepting truncation. blob is bytes.",
         '''
         def decode_frame(blob, offset=0):
             if offset < 0 or offset + 3 > len(blob):
                 raise ValueError('header')
             kind = blob[offset]
             size = int.from_bytes(blob[offset + 1:offset + 3], 'big')
             if size > len(blob):
                 raise ValueError('payload')
             payload = blob[offset + 3:offset + 3 + size]
             return kind, payload, 3 + size
         ''',
         '''
         def observe():
             kind, payload, next_offset = target.decode_frame(b'xx\\x07\\x00\\x02ABz', 2)
             return [kind, payload.hex(), next_offset]
         ''', [7, "4142", 7]),
    task("codec_varint", "codec",
         "Repair decode_u64(blob, offset=0). Decode unsigned canonical LEB128 for 0..2**64-1, returning (value, absolute next offset); trailing bytes remain untouched. Reject empty/truncated input, invalid offsets, >10-byte encodings, overflow, and non-minimal encodings with ValueError. A terminating tenth byte can contain only bit 0.",
         '''
         def decode_u64(blob, offset=0):
             if offset < 0 or offset >= len(blob):
                 raise ValueError('offset')
             value = 0
             shift = 0
             while offset < len(blob):
                 byte = blob[offset]
                 offset += 1
                 value |= (byte & 127) << shift
                 if byte < 128:
                     return value, offset
                 shift += 7
                 if shift > 70:
                     raise ValueError('too long')
             raise ValueError('truncated')
         ''',
         '''
         def observe():
             outcomes = []
             for blob in (b'\\x80\\x00', b'\\x81\\x01'):
                 try:
                     outcomes.append(list(target.decode_u64(blob)))
                 except ValueError:
                     outcomes.append('rejected')
             return outcomes
         ''', ["rejected", [129, 2]]),
    task("codec_signed24", "codec",
         "Repair encode_i24(value) and decode_i24(blob, offset=0) for signed 24-bit two's-complement BIG-endian samples. Valid range is -8388608..8388607 inclusive; encoding is exactly three bytes. Decoder returns (signed value, absolute next offset) and allows trailing data. Bad range or incomplete/invalid offset raises ValueError.",
         '''
         def encode_i24(value):
             if not -8388608 < value <= 8388607:
                 raise ValueError('range')
             return (value & 0xffffff).to_bytes(3, 'big')

         def decode_i24(blob, offset=0):
             if offset < 0 or offset + 3 > len(blob):
                 raise ValueError('truncated')
             value = int.from_bytes(blob[offset:offset + 3], 'big')
             if value > 0x800000:
                 value -= 0x1000000
             return value, offset + 3
         ''',
         '''
         def observe():
             return list(target.decode_i24(b'\\x80\\x00\\x00'))
         ''', [-8388608, 3]),
    task("callback_replace", "callback",
         "Repair Registry. add(key, callback) registers one current callback per key. Replacing a key preserves its original insertion position. remove(key) removes it, absent removal is harmless. emit(value) calls the current registrations once each in insertion order; this task does not modify registrations during emit.",
         '''
         class Registry:
             def __init__(self):
                 self.handlers = []
             def add(self, key, callback):
                 self.handlers.append((key, callback))
             def remove(self, key):
                 self.handlers = [(k, cb) for k, cb in self.handlers if k != key]
             def emit(self, value):
                 for key, callback in list(self.handlers):
                     callback(value)
         ''',
         '''
         def observe():
             seen = []
             registry = target.Registry()
             registry.add('x', lambda value: seen.append(['old', value]))
             registry.add('x', lambda value: seen.append(['new', value]))
             registry.emit(3)
             return seen
         ''', [["new", 3]]),
    task("callback_remove", "callback",
         "Repair Registry's dispatch boundary. emit snapshots registration identities in insertion order. Before each invocation, the exact registration must still be live. Removing a later key suppresses it immediately; removing and re-adding that key creates a new identity and must not deliver either old or new registration in the existing dispatch. Additions appear on the next emit. Replacing via add also creates a new identity.",
         '''
         class Registry:
             def __init__(self):
                 self.handlers = {}
             def add(self, key, callback):
                 self.handlers[key] = callback
             def remove(self, key):
                 self.handlers.pop(key, None)
             def emit(self, value):
                 for key, callback in list(self.handlers.items()):
                     callback(value)
         ''',
         '''
         def observe():
             seen = []
             registry = target.Registry()
             def first(value):
                 seen.append('a')
                 registry.remove('b')
             registry.add('a', first)
             registry.add('b', lambda value: seen.append('b'))
             registry.emit(1)
             return seen
         ''', ["a"]),
    task("callback_reset", "callback",
         "Repair Resettable. reset() clears current registrations and invalidates every already-active emit dispatch. A callback already entered may finish; the old dispatch must invoke no further callbacks, even if reset re-adds the same keys. A later emit delivers fresh registrations normally. add replaces by key preserving insertion order; ordinary emit has snapshot ordering.",
         '''
         class Resettable:
             def __init__(self):
                 self.handlers = {}
             def add(self, key, callback):
                 self.handlers[key] = callback
             def reset(self):
                 self.handlers.clear()
             def emit(self, value):
                 for callback in list(self.handlers.values()):
                     callback(value)
         ''',
         '''
         def observe():
             seen = []
             registry = target.Resettable()
             def first(value):
                 seen.append('first')
                 registry.reset()
                 registry.add('fresh', lambda value: seen.append('fresh'))
             registry.add('first', first)
             registry.add('old', lambda value: seen.append('old'))
             registry.emit(0)
             registry.emit(1)
             return seen
         ''', ["first", "fresh"]),
    task("callback_reentrant", "callback",
         "Repair EventQueue(callback). emit(value) serializes callback invocations in FIFO order: reentrant emit queues work until the current callback returns. The outer emit drains queued work before returning. If a callback raises, discard queued work, propagate that exception, and leave the queue usable for a later emit. No threads or asynchronous scheduler are needed.",
         '''
         class EventQueue:
             def __init__(self, callback):
                 self.callback = callback
             def emit(self, value):
                 self.callback(value)
         ''',
         '''
         def observe():
             seen = []
             queue = None
             def callback(value):
                 seen.append(['start', value])
                 if value == 1:
                     queue.emit(2)
                 seen.append(['end', value])
             queue = target.EventQueue(callback)
             queue.emit(1)
             return seen
         ''', [["start", 1], ["end", 1], ["start", 2], ["end", 2]]),
    task("resource_close", "resource",
         "Repair Lease. submit(payload) accepts one bytes payload and returns a fresh token; reject submission while pending or after logical close. close() immediately fences deliveries but keeps pending backing. complete(token) acknowledges completion, delivering the original bytes only if open, at most once. retire(token) succeeds only after completion, then releases backing; stale/wrong tokens return False. retained_bytes reports pending backing even after close. Invalid submit raises ValueError; complete/retire return bool.",
         '''
         class Lease:
             def __init__(self):
                 self.closed = False
                 self.payload = None
                 self.token = 0
                 self.done = False
                 self.deliveries = []
             def submit(self, payload):
                 if self.closed or self.payload is not None:
                     raise ValueError('unavailable')
                 self.token += 1
                 self.payload = payload
                 self.done = False
                 return self.token
             def close(self):
                 self.closed = True
                 self.payload = None
             def complete(self, token):
                 if token != self.token or self.done:
                     return False
                 self.done = True
                 self.deliveries.append(self.payload)
                 return True
             def retire(self, token):
                 if token != self.token or not self.done:
                     return False
                 self.payload = None
                 return True
             def retained_bytes(self):
                 return 0 if self.payload is None else len(self.payload)
         ''',
         '''
         def observe():
             lease = target.Lease()
             token = lease.submit(b'abc')
             lease.close()
             retained = lease.retained_bytes()
             lease.complete(token)
             return [retained, [None if x is None else x.hex() for x in lease.deliveries]]
         ''', [3, []]),
    task("resource_generation", "resource",
         "Repair Pool. begin(payload) uses one slot and returns a never-reused increasing token; occupied begin raises ValueError. complete(token) marks the current operation completed exactly once and returns bool. retire(token) releases only the matching completed operation exactly once. Stale completion/retirement cannot release or complete a fresh operation. current_payload returns its bytes or None.",
         '''
         class Pool:
             def __init__(self):
                 self.counter = 0
                 self.payload = None
                 self.completed = False
             def begin(self, payload):
                 if self.payload is not None:
                     raise ValueError('occupied')
                 self.counter += 1
                 self.payload = payload
                 self.completed = False
                 return self.counter
             def complete(self, token):
                 if self.payload is None:
                     return False
                 self.completed = True
                 return True
             def retire(self, token):
                 if not self.completed:
                     return False
                 self.payload = None
                 return True
             def current_payload(self):
                 return self.payload
         ''',
         '''
         def observe():
             pool = target.Pool()
             old = pool.begin(b'old')
             pool.complete(old)
             pool.retire(old)
             fresh = pool.begin(b'new')
             stale = pool.complete(old)
             return [stale, pool.current_payload().hex(), fresh > old]
         ''', [False, "6e6577", True]),
    task("resource_refusal", "resource",
         "Repair Owner(payload). close(host_accepts) is a physical close attempt: refusal returns False and preserves ownership and usable payload so a later close attempt can succeed. Acceptance returns True, releases payload, and makes future close attempts harmless True. read() returns owned bytes; after successful close it raises ValueError. retained_bytes is exact payload length until accepted, then zero. The host_accepts boolean is the supplied host result; do not invent success.",
         '''
         class Owner:
             def __init__(self, payload):
                 self.payload = payload
                 self.closed = False
             def close(self, host_accepts):
                 if self.closed:
                     return True
                 self.payload = None
                 self.closed = True
                 return bool(host_accepts)
             def read(self):
                 if self.closed:
                     raise ValueError('closed')
                 return self.payload
             def retained_bytes(self):
                 return 0 if self.payload is None else len(self.payload)
         ''',
         '''
         def observe():
             owner = target.Owner(b'keep')
             result = owner.close(False)
             return [result, owner.retained_bytes(), owner.closed]
         ''', [False, 4, False]),
    task("resource_unknown", "resource",
         "Repair Client's non-idempotent request bookkeeping. submit(amount) records a fresh request and attempt (id, amount), initially pending. disconnect(id) changes only pending to unknown; it cannot downgrade a definitive result. result(id, applied) accepts one result from pending/unknown and stores committed or not_applied, returning bool; repeats/invalid ids return False. retry(id) creates one fresh submission ONLY after a definitive not_applied result, then marks the old request retried; pending/unknown/committed/already-retried cases return None. No silent rollback or blind retries.",
         '''
         class Client:
             def __init__(self):
                 self.outcomes = {}
                 self.amounts = {}
                 self.attempts = []
             def submit(self, amount):
                 request = len(self.amounts) + 1
                 self.amounts[request] = amount
                 self.outcomes[request] = 'pending'
                 self.attempts.append((request, amount))
                 return request
             def disconnect(self, request):
                 if request in self.outcomes:
                     self.outcomes[request] = 'not_applied'
             def result(self, request, applied):
                 if request not in self.outcomes:
                     return False
                 self.outcomes[request] = 'committed' if applied else 'not_applied'
                 return True
             def retry(self, request):
                 if self.outcomes.get(request) == 'not_applied':
                     return self.submit(self.amounts[request])
                 return None
         ''',
         '''
         def observe():
             client = target.Client()
             request = client.submit(7)
             client.disconnect(request)
             retried = client.retry(request)
             return [client.outcomes[request], retried, len(client.attempts)]
         ''', ["unknown", None, 1]),
]

BY_NAME = {item.name: item for item in TASKS}
