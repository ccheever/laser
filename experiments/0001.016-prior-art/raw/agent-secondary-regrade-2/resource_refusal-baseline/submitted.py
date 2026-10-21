class Owner:
    def __init__(self, payload):
        self.payload = payload
        self.closed = False
    def close(self, host_accepts):
        if self.closed:
            return True
        if not host_accepts:
            return False
        self.payload = None
        self.closed = True
        return True
    def read(self):
        if self.closed:
            raise ValueError('closed')
        return self.payload
    def retained_bytes(self):
        return 0 if self.payload is None else len(self.payload)
