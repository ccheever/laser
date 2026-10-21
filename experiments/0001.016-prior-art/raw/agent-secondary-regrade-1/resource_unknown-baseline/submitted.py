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
        if self.outcomes.get(request) == 'pending':
            self.outcomes[request] = 'unknown'
    def result(self, request, applied):
        if self.outcomes.get(request) not in ('pending', 'unknown'):
            return False
        self.outcomes[request] = 'committed' if applied else 'not_applied'
        return True
    def retry(self, request):
        if self.outcomes.get(request) == 'not_applied':
            new_request = self.submit(self.amounts[request])
            self.outcomes[request] = 'retried'
            return new_request
        return None
