"""Private reference repairs used only to validate the independent grader."""
import inspect


def encode_frames(items):
    result = []
    for kind, payload in items:
        if not isinstance(kind, int) or kind not in range(256) or not isinstance(payload, bytes) or len(payload) > 65535:
            raise ValueError("invalid frame")
        result.append(bytes([kind, len(payload) // 256, len(payload) % 256]) + payload)
    return b"".join(result)


def decode_frame(blob, offset=0):
    if offset < 0 or offset > len(blob) - 3:
        raise ValueError("header")
    size = blob[offset + 1] * 256 + blob[offset + 2]
    end = offset + 3 + size
    if end > len(blob):
        raise ValueError("payload")
    return blob[offset], blob[offset + 3:end], end


def decode_u64(blob, offset=0):
    start = offset
    if start < 0:
        raise ValueError("offset")
    parts = []
    for index in range(10):
        if offset >= len(blob):
            raise ValueError("truncated")
        byte = blob[offset]
        parts.append(byte & 127)
        offset += 1
        if not byte & 128:
            if index > 0 and parts[-1] == 0 or index == 9 and byte > 1:
                raise ValueError("not canonical u64")
            return sum(part * (128 ** position) for position, part in enumerate(parts)), offset
    raise ValueError("overflow")


def encode_i24(value):
    if value < -(2 ** 23) or value >= 2 ** 23:
        raise ValueError("range")
    return value.to_bytes(3, "big", signed=True)


def decode_i24(blob, offset=0):
    if offset < 0 or len(blob) - offset < 3:
        raise ValueError("truncated")
    return int.from_bytes(blob[offset:offset + 3], "big", signed=True), offset + 3


class RegistryReplace:
    def __init__(self):
        self.handlers = {}
    def add(self, key, callback):
        self.handlers[key] = callback
    def remove(self, key):
        self.handlers.pop(key, None)
    def emit(self, value):
        for callback in list(self.handlers.values()):
            callback(value)


class RegistryRemove:
    def __init__(self):
        self.handlers = {}
        self.next_identity = 0
    def add(self, key, callback):
        self.next_identity += 1
        self.handlers[key] = (self.next_identity, callback)
    def remove(self, key):
        self.handlers.pop(key, None)
    def emit(self, value):
        for key, entry in list(self.handlers.items()):
            if self.handlers.get(key) == entry:
                entry[1](value)


class Resettable:
    def __init__(self):
        self.handlers = {}
        self.epoch = 0
    def add(self, key, callback):
        self.handlers[key] = callback
    def reset(self):
        self.epoch += 1
        self.handlers = {}
    def emit(self, value):
        epoch = self.epoch
        callbacks = tuple(self.handlers.values())
        for callback in callbacks:
            if epoch != self.epoch:
                break
            callback(value)


class EventQueue:
    def __init__(self, callback):
        self.callback = callback
        self.pending = []
        self.running = False
    def emit(self, value):
        self.pending.append(value)
        if self.running:
            return
        self.running = True
        try:
            while self.pending:
                value = self.pending.pop(0)
                self.callback(value)
        except BaseException:
            self.pending.clear()
            raise
        finally:
            self.running = False


class Lease:
    def __init__(self):
        self.closed = False
        self.payload = None
        self.token = 0
        self.done = False
        self.deliveries = []
    def submit(self, payload):
        if self.closed or self.payload is not None:
            raise ValueError("unavailable")
        self.token += 1
        self.payload = payload
        self.done = False
        return self.token
    def close(self):
        self.closed = True
    def complete(self, token):
        if token != self.token or self.payload is None or self.done:
            return False
        self.done = True
        if not self.closed:
            self.deliveries.append(self.payload)
        return True
    def retire(self, token):
        if token != self.token or self.payload is None or not self.done:
            return False
        self.payload = None
        return True
    def retained_bytes(self):
        return 0 if self.payload is None else len(self.payload)


class Pool:
    def __init__(self):
        self.counter = 0
        self.payload = None
        self.completed = False
    def begin(self, payload):
        if self.payload is not None:
            raise ValueError("occupied")
        self.counter += 1
        self.payload = payload
        self.completed = False
        return self.counter
    def complete(self, token):
        if self.payload is None or token != self.counter or self.completed:
            return False
        self.completed = True
        return True
    def retire(self, token):
        if self.payload is None or token != self.counter or not self.completed:
            return False
        self.payload = None
        return True
    def current_payload(self):
        return self.payload


class Owner:
    def __init__(self, payload):
        self.payload = payload
        self.closed = False
    def close(self, host_accepts):
        if self.closed:
            return True
        if not host_accepts:
            return False
        self.closed = True
        self.payload = None
        return True
    def read(self):
        if self.closed:
            raise ValueError("closed")
        return self.payload
    def retained_bytes(self):
        return 0 if self.payload is None else len(self.payload)


class Client:
    def __init__(self):
        self.outcomes = {}
        self.amounts = {}
        self.attempts = []
    def submit(self, amount):
        request = len(self.amounts) + 1
        self.amounts[request] = amount
        self.outcomes[request] = "pending"
        self.attempts.append((request, amount))
        return request
    def disconnect(self, request):
        if self.outcomes.get(request) == "pending":
            self.outcomes[request] = "unknown"
    def result(self, request, applied):
        if self.outcomes.get(request) not in ("pending", "unknown"):
            return False
        self.outcomes[request] = "committed" if applied else "not_applied"
        return True
    def retry(self, request):
        if self.outcomes.get(request) != "not_applied":
            return None
        self.outcomes[request] = "retried"
        return self.submit(self.amounts[request])


REPAIRS = {
    "codec_frames": inspect.getsource(encode_frames),
    "codec_offsets": inspect.getsource(decode_frame),
    "codec_varint": inspect.getsource(decode_u64),
    "codec_signed24": inspect.getsource(encode_i24) + "\n" + inspect.getsource(decode_i24),
    "callback_replace": inspect.getsource(RegistryReplace).replace("RegistryReplace", "Registry"),
    "callback_remove": inspect.getsource(RegistryRemove).replace("RegistryRemove", "Registry"),
    "callback_reset": inspect.getsource(Resettable),
    "callback_reentrant": inspect.getsource(EventQueue),
    "resource_close": inspect.getsource(Lease),
    "resource_generation": inspect.getsource(Pool),
    "resource_refusal": inspect.getsource(Owner),
    "resource_unknown": inspect.getsource(Client),
}
