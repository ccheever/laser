class Registry:
    def __init__(self):
        self.handlers = {}
        self._registration_ids = {}
    def add(self, key, callback):
        self.handlers[key] = callback
        self._registration_ids[key] = object()
    def remove(self, key):
        self.handlers.pop(key, None)
        self._registration_ids.pop(key, None)
    def emit(self, value):
        snapshot = [
            (key, callback, self._registration_ids[key])
            for key, callback in self.handlers.items()
        ]
        for key, callback, registration_id in snapshot:
            if self._registration_ids.get(key) is registration_id:
                callback(value)
