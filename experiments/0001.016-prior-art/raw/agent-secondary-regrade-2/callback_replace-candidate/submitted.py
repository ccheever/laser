class Registry:
    def __init__(self):
        self.handlers = []
    def add(self, key, callback):
        for index, (registered_key, _) in enumerate(self.handlers):
            if registered_key == key:
                self.handlers[index] = (registered_key, callback)
                return
        self.handlers.append((key, callback))
    def remove(self, key):
        self.handlers = [(k, cb) for k, cb in self.handlers if k != key]
    def emit(self, value):
        for key, callback in list(self.handlers):
            callback(value)
