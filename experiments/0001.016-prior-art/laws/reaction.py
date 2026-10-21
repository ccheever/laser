"""Finite reaction candidate and separately represented ordinary state machine."""

from collections import deque
from dataclasses import dataclass, replace


@dataclass(frozen=True)
class Reaction:
    generation: int = 0
    enabled: bool = True
    listeners: int = 3
    finished: int = 0
    queue: tuple = ()
    held: int = -1
    advances: int = 0


def actions():
    return tuple(
        [("complete", generation, operation, value)
         for generation in range(2) for operation in range(2)
         for value in (-1, 0, 1)]
        + [("close", 0), ("close", 1), ("reset",),
           ("enable",), ("disable",), ("drain",)]
    )


# @ref LLP 0001.016#47-explicit-reactions-and-temporal-observers — reactions
# publish ordered commands; the adapter rechecks live registration identities.
def transition(state, event, close_b=False, defect=""):
    kind = event[0]
    if kind == "close":
        listeners = state.listeners & ~(1 << event[1])
        finished = state.finished
        if defect == "early_retirement" and listeners == 0:
            finished |= 3 << (2 * state.generation)
        return replace(state, listeners=listeners, finished=finished), (), "closed"
    if kind == "reset":
        if state.generation == 1:
            return state, (), "generation_limit"
        held = state.held if defect == "missing_reset" else -1
        return replace(state, generation=1, listeners=3, held=held, advances=0), (), "reset"
    if kind in ("enable", "disable"):
        return replace(state, enabled=kind == "enable"), (), "clock"
    if kind == "complete":
        _, generation, operation, value = event
        token = 1 << (2 * generation + operation)
        if generation > state.generation:
            return state, (), "not_started"
        if state.finished & token:
            return state, (), "duplicate"
        if generation == state.generation and len(state.queue) == 2:
            return state, (), "backpressure"
        queue = state.queue
        if generation == state.generation:
            queue += ((generation, operation, value, state.listeners),)
        return replace(state, finished=state.finished | token, queue=queue), (), "retired"
    if not state.enabled:
        return state, (), "inactive"
    commands = []
    listeners, held, advances = state.listeners, state.held, state.advances
    for generation, operation, value, snapshot in state.queue:
        if generation != state.generation and defect != "stale_callback":
            continue
        if value == -1 or (defect == "false_as_absent" and value == 0):
            continue
        if defect == "wrong_first_step" and advances == 0:
            advances += 1
            continue
        held, advances = value, advances + 1
        order = (1, 0) if defect == "wrong_order" else (0, 1)
        for listener in order:
            live = snapshot if defect == "snapshot_keeps_closed" else snapshot & listeners
            if live & (1 << listener):
                commands.append((generation, operation, listener, value, advances))
                if close_b and listener == 0:
                    listeners &= ~2
    return replace(state, queue=(), listeners=listeners, held=held,
                   advances=advances), tuple(commands), "drained"


class OrdinaryMachine:
    """Imperative host-style oracle: records and named registrations, no bitsets."""

    def __init__(self):
        self.epoch = 0
        self.awake = True
        self.open = {"A", "B"}
        self.retired = set()
        self.mailbox = []
        self.last_value = None
        self.steps = 0

    def clone(self):
        other = OrdinaryMachine()
        other.epoch, other.awake = self.epoch, self.awake
        other.open, other.retired = self.open.copy(), self.retired.copy()
        other.mailbox = self.mailbox.copy()
        other.last_value, other.steps = self.last_value, self.steps
        return other

    def apply(self, event, close_b):
        if event[0] == "complete":
            generation, operation, value = event[1:]
            identity = (generation, operation)
            if generation > self.epoch:
                return (), "not_started"
            if identity in self.retired:
                return (), "duplicate"
            if generation == self.epoch and len(self.mailbox) >= 2:
                return (), "backpressure"
            self.retired.add(identity)
            if generation == self.epoch:
                admitted = tuple(name for name in ("A", "B") if name in self.open)
                payload = None if value == -1 else bool(value)
                self.mailbox.append((identity, payload, admitted))
            return (), "retired"
        if event[0] == "close":
            self.open.discard(("A", "B")[event[1]])
            return (), "closed"
        if event[0] == "reset":
            if self.epoch:
                return (), "generation_limit"
            self.epoch = 1
            self.open = {"A", "B"}
            self.last_value, self.steps = None, 0
            return (), "reset"
        if event[0] in ("enable", "disable"):
            self.awake = event[0] == "enable"
            return (), "clock"
        if not self.awake:
            return (), "inactive"
        emitted = []
        work, self.mailbox = self.mailbox, []
        for (generation, operation), payload, admitted in work:
            if generation != self.epoch or payload is None:
                continue
            self.steps += 1
            self.last_value = payload
            for name in admitted:
                if name not in self.open:
                    continue
                emitted.append((generation, operation, ("A", "B").index(name),
                                int(payload), self.steps))
                if close_b and name == "A":
                    self.open.discard("B")
        return tuple(emitted), "drained"

    def observation(self):
        return (self.epoch, self.awake, tuple(sorted(self.open)),
                tuple(sorted(self.retired)),
                tuple((identity, payload, names) for identity, payload, names in self.mailbox),
                self.last_value, self.steps)


def candidate_observation(state):
    names = tuple(name for i, name in enumerate(("A", "B")) if state.listeners & (1 << i))
    retired = tuple((g, op) for g in range(2) for op in range(2)
                    if state.finished & (1 << (g * 2 + op)))
    mailbox = tuple(((g, op), None if value == -1 else bool(value),
                     tuple(name for i, name in enumerate(("A", "B")) if mask & (1 << i)))
                    for g, op, value, mask in state.queue)
    return (state.generation, state.enabled, names, retired, mailbox,
            None if state.held == -1 else bool(state.held), state.advances)


def witness_path(parents, state, final_event):
    path = [final_event]
    while parents[state] is not None:
        previous, event = parents[state]
        path.append(event)
        state = previous
    return [list(event) for event in reversed(path)]


def explore(close_b=False, defect=""):
    initial = Reaction()
    pending = deque([(initial, OrdinaryMachine())])
    parents = {initial: None}
    counts = {"states": 0, "transitions": 0, "duplicate_successors": 0,
              "backpressure_edges": 0, "unstarted_generation_edges": 0,
              "generation_limit_edges": 0, "delivering_edges": 0,
              "callbacks": 0, "retirement_edges": 0, "inactive_edges": 0}
    while pending:
        state, reference = pending.popleft()
        counts["states"] += 1
        for event in actions():
            following, actual, status = transition(state, event, close_b, defect)
            ordinary = reference.clone()
            expected, expected_status = ordinary.apply(event, close_b)
            counts["transitions"] += 1
            counts["callbacks"] += len(actual)
            counts["delivering_edges"] += bool(actual)
            counts["retirement_edges"] += status == "retired"
            counts["inactive_edges"] += status == "inactive"
            for outcome, key in (("backpressure", "backpressure_edges"),
                                 ("not_started", "unstarted_generation_edges"),
                                 ("generation_limit", "generation_limit_edges")):
                counts[key] += status == outcome
            if (actual != expected or status != expected_status
                    or candidate_observation(following) != ordinary.observation()):
                return {"exhaustive": False, "counts": counts, "detected": True,
                        "witness": witness_path(parents, state, event),
                        "actual_commands": actual, "expected_commands": expected,
                        "actual_state": candidate_observation(following),
                        "expected_state": ordinary.observation()}
            if following in parents:
                counts["duplicate_successors"] += 1
            else:
                parents[following] = (state, event)
                pending.append((following, ordinary))
    return {"exhaustive": True, "counts": counts, "detected": False,
            "pruning": "Only identical complete candidate states merged, after oracle equality; no symmetry pruning."}


def progress_fixture(close_b):
    schedule = [("complete", 0, 0, 0), ("drain",), ("disable",),
                ("complete", 0, 1, 1), ("drain",), ("enable",), ("drain",),
                ("reset",), ("complete", 1, 0, 0), ("drain",),
                ("close", 0), ("close", 1), ("complete", 1, 1, 1), ("drain",)]
    candidate, ordinary = Reaction(), OrdinaryMachine()
    callbacks = []
    failures = []
    for event in schedule:
        candidate, emitted, status = transition(candidate, event, close_b)
        expected, expected_status = ordinary.apply(event, close_b)
        callbacks.extend(emitted)
        if (emitted != expected or status != expected_status
                or candidate_observation(candidate) != ordinary.observation()):
            failures.append(list(event))
    # A handwritten outcome also prevents a pair of equally refusing models passing.
    expected_callbacks = [(0, 0, 0, 0, 1), (0, 1, 0, 1, 2), (1, 0, 0, 0, 1)]
    if not close_b:
        expected_callbacks = [entry for row in expected_callbacks
                              for entry in (row, (row[0], row[1], 1, row[3], row[4]))]
    passed = (not failures and callbacks == expected_callbacks and candidate.finished == 15
              and candidate.listeners == 0 and not candidate.queue
              and candidate.held == 1 and candidate.advances == 2)
    return {"passed": passed, "schedule": schedule, "callbacks": callbacks,
            "expected_callbacks": expected_callbacks, "all_four_host_operations_retired": candidate.finished == 15,
            "closed_application_captures": candidate.listeners == 0,
            "final_state": candidate_observation(candidate), "mismatch_events": failures}


def run():
    ordinary = explore()
    closes_during_delivery = explore(close_b=True)
    controls = {}
    for defect in ("false_as_absent", "wrong_first_step", "missing_reset",
                   "wrong_order", "stale_callback", "snapshot_keeps_closed", "early_retirement"):
        controls[defect] = explore(close_b=defect == "snapshot_keeps_closed", defect=defect)
    fixtures = [progress_fixture(False), progress_fixture(True)]
    passed = (ordinary["exhaustive"] and closes_during_delivery["exhaustive"]
              and all(value["detected"] for value in controls.values())
              and all(value["passed"] for value in fixtures))
    return {"passed": passed, "domain": {
        "registration_slots_per_generation": 2, "generations": 2,
        "host_operations_per_generation": 2, "input_values": ["absent", False, True],
        "queue_capacity": 2, "max_batch": 2, "action_count": len(actions()),
        "initialization": "Both callbacks open; held value absent; zero admitted present steps.",
        "semantics": "FIFO, snapshot IDs in A/B order, live generation/open check immediately before callback; A optionally closes B; absent freezes held value, inactive drain freezes queue, reset initializes new generation and retains old IDs for fencing.",
        "bounds": "No depth cutoff: fixed point over all reachable finite states. Repeated completions are duplicate self loops. New host operations beyond four and generations beyond two are outside this model."},
        "normal_callbacks": ordinary, "a_closes_b": closes_during_delivery,
        "progress_fixtures": fixtures, "controls": controls,
        "liveness_assumptions": ["Caller eventually enables and drains the clock.",
                                 "Each pending host operation eventually completes or is retired by the host; this model has only completion retirement.",
                                 "Backpressured host completion is retried after a drain; no event coalescing or loss is permitted.",
                                 "Callbacks terminate and do not trap; no synchronous return-value callback is deferred."]}
