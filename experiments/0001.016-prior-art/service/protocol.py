"""Matched competent guards and runtime-modeled owned transitions."""
# @ref LLP 0001.016#43-protocol-state-and-cancellation-outcomes — guard at the actual dispatch and retain refused owners.
from dataclasses import dataclass
from enum import Enum


class Phase(Enum):
    PENDING = "pending"
    COMPLETE = "complete"
    RETIRED = "retired"


@dataclass
class GuardRecord:
    phase: Phase = Phase.PENDING
    delivered: bool = False


class Guarded:
    """A competent enum/guard baseline; named mutations are unsafe controls."""
    def __init__(self, rig, policy="safe"):
        self.rig, self.policy = rig, policy
        self.records = {}
        self.current = None
        self.closed = False
        self.revoked = False

    def submit(self, payload, **options):
        if self.closed or self.revoked or self.current is not None:
            self.rig.log("submit_refused", reason="closed" if self.closed else
                         "revoked" if self.revoked else "occupied")
            return None
        token = self.rig.start_operation(payload, **options)
        self.records[token] = GuardRecord()
        self.current = token
        return token

    def close(self):
        self.closed = True
        self.rig.log("logical_close")
        if self.current:
            response = self.rig.cancel(self.current)
            if self.policy in ("release_on_close", "drop_refused_owner"):
                self.rig.release_and_reuse(self.current)
                self.current = None
            return response
        return None

    def revoke(self):
        self.revoked = True
        self.rig.log("revocation")

    def result(self, token, payload):
        self.records[token].phase = Phase.COMPLETE
        self.callback(token, payload)

    def callback(self, token, payload):
        record = self.records.get(token)
        target = self.current
        reason = None
        if record is None or target is None:
            reason = "no_pending_owner"
        elif target != token and self.policy != "ignore_generation":
            reason = "generation"
        elif record.phase != Phase.COMPLETE and self.policy not in ("ignore_order", "ignore_generation"):
            reason = "order"
        elif self.closed and self.policy != "late_delivery":
            reason = "closed"
        elif self.revoked and self.policy != "ignore_revocation":
            reason = "revoked"
        elif record.delivered and self.policy not in ("duplicate_delivery", "ignore_generation"):
            reason = "duplicate"
        if reason:
            self.rig.log("callback_refused", token=token, reason=reason)
            return
        self.rig.deliver(token, target, payload)
        self.records[target].delivered = True

    def retired(self, token):
        self.records[token].phase = Phase.RETIRED
        self.rig.release(token)
        if self.current == token:
            self.current = None


@dataclass
class OwnedState:
    kind: str
    live: bool = True

    def move(self, kind):
        if not self.live:
            raise RuntimeError("consumed Python state token")
        self.live = False
        return OwnedState(kind)


class Owned:
    """Runtime linear-token model, not Python-enforced or Fire static ownership."""
    def __init__(self, rig):
        self.rig = rig
        self.subscription = OwnedState("open")
        self.authority = OwnedState("granted")
        self.owners = {}
        self.slot = None

    def submit(self, payload, **options):
        if self.subscription.kind != "open" or self.authority.kind != "granted" or self.slot:
            self.rig.log("submit_refused", reason="closed" if self.subscription.kind != "open" else
                         "revoked" if self.authority.kind != "granted" else "occupied")
            return None
        token = self.rig.start_operation(payload, **options)
        self.owners[token] = OwnedState("pending")
        self.slot = token
        return token

    def close(self):
        if self.subscription.kind == "open":
            self.subscription = self.subscription.move("closed")
        self.rig.log("logical_close")
        if self.slot:
            owner = self.owners[self.slot]
            self.owners[self.slot] = owner.move("draining")
            return self.rig.cancel(self.slot)
        return None

    def revoke(self):
        self.authority = self.authority.move("revoked")
        self.rig.log("revocation")

    def result(self, token, payload):
        owner = self.owners[token]
        kind = "closed_complete" if owner.kind == "draining" else "complete"
        self.owners[token] = owner.move(kind)
        self.callback(token, payload)

    def callback(self, token, payload):
        owner = self.owners.get(token)
        if token != self.slot:
            reason = "generation"
        elif owner is None or owner.kind != "complete":
            reason = "order_or_consumed"
        elif self.subscription.kind != "open":
            reason = "closed"
        elif self.authority.kind != "granted":
            reason = "revoked"
        else:
            self.owners[token] = owner.move("delivered")
            self.rig.deliver(token, token, payload)
            return
        self.rig.log("callback_refused", token=token, reason=reason)

    def retired(self, token):
        self.owners[token] = self.owners[token].move("retired")
        self.rig.release(token)
        if self.slot == token:
            self.slot = None
