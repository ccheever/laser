class Resettable:
    def __init__(self):
        self.handlers = {}
        self._generation = 0
    def add(self, key, callback):
        self.handlers[key] = callback
    def reset(self):
        self._generation += 1
        self.handlers.clear()
    def emit(self, value):
        generation = self._generation
        for callback in list(self.handlers.values()):
            if generation != self._generation:
                break
            callback(value)
