class Pool:
    def __init__(self):
        self.counter = 0
        self.active_token = None
        self.payload = None
        self.completed = False
    def begin(self, payload):
        if self.active_token is not None:
            raise ValueError('occupied')
        self.counter += 1
        self.active_token = self.counter
        self.payload = payload
        self.completed = False
        return self.counter
    def complete(self, token):
        if self.active_token is None or token != self.active_token or self.completed:
            return False
        self.completed = True
        return True
    def retire(self, token):
        if self.active_token is None or token != self.active_token or not self.completed:
            return False
        self.payload = None
        self.active_token = None
        self.completed = False
        return True
    def current_payload(self):
        return self.payload
