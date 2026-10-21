from collections import deque


class EventQueue:
    def __init__(self, callback):
        self.callback = callback
        self._pending = deque()
        self._draining = False

    def emit(self, value):
        self._pending.append(value)
        if self._draining:
            return

        self._draining = True
        try:
            while self._pending:
                self.callback(self._pending.popleft())
        except BaseException:
            self._pending.clear()
            raise
        finally:
            self._draining = False
