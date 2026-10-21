class Registry:
    def __init__(self):
        self.handlers = {}
    def add(self, key, callback):
        # Each add creates a distinct registration, even for the same callback.
        self.handlers[key] = (callback,)
    def remove(self, key):
        self.handlers.pop(key, None)
    def emit(self, value):
        for key, registration in list(self.handlers.items()):
            if self.handlers.get(key) is registration:
                registration[0](value)
