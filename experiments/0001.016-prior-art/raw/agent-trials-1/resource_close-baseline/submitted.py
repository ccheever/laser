class Lease:
    def __init__(self):
        self.closed = False
        self.payload = None
        self.token = None
        self.done = False
        self.deliveries = []
    def submit(self, payload):
        if not isinstance(payload, bytes):
            raise ValueError('payload must be bytes')
        if self.closed or self.payload is not None:
            raise ValueError('unavailable')
        self.token = object()
        self.payload = payload
        self.done = False
        return self.token
    def close(self):
        self.closed = True
    def complete(self, token):
        if self.payload is None or token is not self.token or self.done:
            return False
        self.done = True
        if not self.closed:
            self.deliveries.append(self.payload)
        return True
    def retire(self, token):
        if self.payload is None or token is not self.token or not self.done:
            return False
        self.payload = None
        self.token = None
        return True
    def retained_bytes(self):
        return 0 if self.payload is None else len(self.payload)
