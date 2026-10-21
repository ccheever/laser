"""Deterministic delayed-completion host, deliberately separate from libcurl."""
from dataclasses import dataclass


class Violation(Exception):
    pass


@dataclass
class Flight:
    generation: int
    size: int
    slot: int
    open: bool = True
    live: bool = True
    cancelled: bool = False


class Host:
    """This host retains a lease until explicit complete, even after cancel."""
    def __init__(self):
        self.flights = {}

    def submit(self, token, size, slot):
        self.flights[token] = (size, slot)

    def complete(self, token):
        self.flights.pop(token)
        return token


class Adapter:
    metadata = 16
    limit = 96

    def __init__(self, host, policy):
        self.host, self.policy = host, policy
        self.leases, self.slots = {}, {}
        self.generation = 0
        self.deliveries, self.stale = [], 0
        self.peak, self.refused_reuse, self.refused_budget = 0, 0, 0
        self.closed_tokens = set()

    def retained(self):
        return sum(x.size + self.metadata for x in self.leases.values() if x.live)

    def submit(self, size, slot):
        if slot in self.slots:
            self.refused_reuse += 1
            return None
        accounted = self.retained()
        if self.policy == 'ignore_retained_budget':
            accounted = sum(x.size + self.metadata for x in self.leases.values() if x.live and x.open)
        if accounted + size + self.metadata > self.limit:
            self.refused_budget += 1
            return None
        self.generation += 1
        token = self.generation
        self.leases[token] = Flight(token, size, slot)
        self.slots[slot] = token
        self.host.submit(token, size, slot)
        self.peak = max(self.peak, self.retained())
        return token

    def close(self, token):
        lease = self.leases[token]
        lease.open = False
        self.closed_tokens.add(token)
        if self.policy == 'close_frees_reuses':
            lease.live = False
            self.slots.pop(lease.slot)

    def cancel(self, token):
        self.leases[token].cancelled = True

    def completion(self, token, slot):
        current = self.slots.get(slot)
        if self.policy != 'missing_generation' and current != token:
            self.stale += 1
            return
        if current is None:
            self.stale += 1
            return
        lease = self.leases[current]
        if lease.open or self.policy == 'late_application_delivery':
            self.deliveries.append((token, current))
        lease.live = False
        self.slots.pop(slot)


def audit(host, adapter):
    """Independent safety oracle observes host obligations and adapter records."""
    for source, target in adapter.deliveries:
        if source != target:
            raise Violation('stale generation delivered to a reused slot')
        if source in adapter.closed_tokens:
            raise Violation('application delivery after logical close')
    for token, (size, slot) in host.flights.items():
        lease = adapter.leases[token]
        if not lease.live or adapter.slots.get(slot) != token:
            raise Violation('host-retained lease released or slot reused before completion')
        if lease.size != size or lease.generation != token:
            raise Violation('host lease identity changed')
    retained = sum(lease.size + 16 for lease in adapter.leases.values() if lease.live)
    if retained > 96:
        raise Violation('retained byte limit exceeded')


def scenario(policy, cycles=32):
    host = Host()
    adapter = Adapter(host, policy)
    checkpoints = []
    for _ in range(cycles):
        old = adapter.submit(64, 0)
        assert old is not None
        audit(host, adapter)
        adapter.close(old)
        audit(host, adapter)
        checkpoints.append(adapter.retained())
        assert not adapter.leases[old].cancelled
        adapter.cancel(old)
        audit(host, adapter)
        assert adapter.retained() == 80 and adapter.leases[old].cancelled
        # Reuse and byte admission are independent checks: a different slot can
        # still exceed the retained budget while the closed first flight drains.
        assert adapter.submit(1, 0) is None
        second = adapter.submit(32, 1)
        audit(host, adapter)
        assert second is None
        adapter.completion(host.complete(old), 0)
        audit(host, adapter)
        assert adapter.retained() == 0
        fresh = adapter.submit(64, 0)
        assert fresh is not None and fresh != old
        # A stale queued notification is not a second host retirement. It must
        # neither deliver to nor release the fresh operation at the same slot.
        adapter.completion(old, 0)
        audit(host, adapter)
        assert adapter.slots[0] == fresh
        adapter.completion(host.complete(fresh), 0)
        audit(host, adapter)
        assert adapter.retained() == 0 and not adapter.slots
    assert len(adapter.deliveries) == cycles
    assert all(value == 80 for value in checkpoints)
    return {'cycles': cycles, 'retained_after_close_each_cycle': 80, 'retained_after_cancel_each_cycle': 80,
            'peak_retained_bytes': adapter.peak, 'post_drain_bytes': adapter.retained(),
            'limit_bytes': Adapter.limit, 'payload_lease_bytes': 64, 'metadata_bytes': Adapter.metadata,
            'reuse_refusals': adapter.refused_reuse, 'budget_refusals': adapter.refused_budget,
            'stale_generation_rejections': adapter.stale, 'application_deliveries': len(adapter.deliveries)}


def run_models():
    expected = {
        'close_frees_reuses': 'host-retained lease released or slot reused before completion',
        'late_application_delivery': 'application delivery after logical close',
        'missing_generation': 'stale generation delivered to a reused slot',
        'ignore_retained_budget': 'retained byte limit exceeded',
    }
    outcomes = [{'name': 'delayed_host_candidate', 'kind': 'candidate', 'passed': True,
                 'observation': scenario('candidate')}]
    for policy, message in expected.items():
        detected, detail = False, None
        try:
            scenario(policy, 1)
        except Violation as exc:
            detail = str(exc)
            detected = detail == message
        outcomes.append({'name': policy, 'kind': 'negative_control',
                         'passed': detected, 'detected': detected, 'violation': detail})
    return outcomes
