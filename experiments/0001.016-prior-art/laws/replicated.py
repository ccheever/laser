"""Small finite graphs for stable answers, completeness, and administration."""

from collections import deque
from itertools import product


def path_to(parents, state, event):
    path = [event]
    while parents[state] is not None:
        state, previous_event = parents[state]
        path.append(previous_event)
    return [list(item) for item in reversed(path)]


def threshold_query(mask):
    return "true" if bin(mask).count("1") >= 3 else "unknown"


# @ref LLP 0001.016#48-merge-laws-stable-queries-and-completeness — a positive
# threshold is stable; duplicate deliveries do not create distinct facts.
def threshold_step(state, event):
    following = list(state)
    if event[0] == "arrive":
        _, replica, fact = event
        following[replica] |= 1 << fact
    else:
        _, source, target = event
        following[target] |= state[source]
    return tuple(following)


def threshold_reference(state, event):
    following = [set(value) for value in state]
    if event[0] == "arrive":
        following[event[1]].add(("a", "b", "c", "d")[event[2]])
    else:
        for value in state[event[1]]:
            following[event[2]].add(value)
    return tuple(frozenset(value) for value in following)


def broken_threshold_fixture(schedule, defect):
    oracle = (frozenset(),) * 3
    scalar_counts = [0, 0, 0]
    for event in schedule:
        oracle = threshold_reference(oracle, event)
        if event[0] == "arrive":
            scalar_counts[event[1]] += 1
        else:
            scalar_counts[event[2]] += scalar_counts[event[1]]
    expected = "true" if len(oracle[0]) >= 3 else "unknown"
    actual = "true" if scalar_counts[0] >= 3 else "unknown"
    if defect == "unknown_relabelled_false" and actual == "unknown":
        actual = "false"
    return {"detected": actual != expected, "witness": schedule,
            "broken_answer": actual, "oracle_answer": expected,
            "distinct_fact_count": len(oracle[0]), "scalar_delivery_count": scalar_counts[0]}


def threshold_model():
    events = tuple([("arrive", replica, fact) for replica in range(3) for fact in range(4)]
                   + [("merge", source, target) for source in range(3) for target in range(3)
                      if source != target])
    initial = (0, 0, 0)
    references = {initial: (frozenset(),) * 3}
    pending = deque([initial])
    counts = {"states": 0, "transitions": 0, "duplicate_successors": 0,
              "idempotent_edges": 0, "true_queries": 0, "unknown_queries": 0,
              "stable_true_edges": 0}
    failures = []
    while pending:
        state = pending.popleft()
        oracle = references[state]
        counts["states"] += 1
        for mask in state:
            counts["true_queries" if threshold_query(mask) == "true" else "unknown_queries"] += 1
        for event in events:
            following = threshold_step(state, event)
            expected = threshold_reference(oracle, event)
            counts["transitions"] += 1
            counts["idempotent_edges"] += following == state
            for replica in range(3):
                query = threshold_query(following[replica])
                reference_query = "true" if len(expected[replica]) >= 3 else "unknown"
                candidate_facts = {name for bit, name in enumerate(("a", "b", "c", "d"))
                                   if following[replica] & (1 << bit)}
                if query != reference_query or candidate_facts != set(expected[replica]):
                    if len(failures) < 8:
                        failures.append({"state": state, "event": event, "replica": replica,
                                         "actual": query, "expected": reference_query})
                if threshold_query(state[replica]) == "true":
                    counts["stable_true_edges"] += 1
                    if query != "true" and len(failures) < 8:
                        failures.append({"retracted_true": [state, event, replica]})
            if following in references:
                counts["duplicate_successors"] += 1
            else:
                references[following] = expected
                pending.append(following)

    # Algebra is exhaustively checked separately, rather than inferred from its name.
    law_failures = []
    for a, b, c in product(range(16), repeat=3):
        if ((a | b) | c != a | (b | c) or a | b != b | a or a | a != a
                or a & (a | b) != a):
            law_failures.append([a, b, c])
    schedule = [("arrive", 0, 0), ("arrive", 0, 0), ("arrive", 1, 1),
                ("merge", 0, 1), ("arrive", 2, 2), ("merge", 1, 2),
                ("merge", 2, 0), ("merge", 0, 1)]
    state = initial
    for event in schedule:
        state = threshold_step(state, event)
    progress = {"passed": state == (7, 7, 7), "schedule": schedule,
                "final_facts": state, "answers": [threshold_query(value) for value in state]}
    duplicate_schedule = [("arrive", 0, 0)] * 3
    controls = {
        "duplicates_counted_as_distinct": broken_threshold_fixture(duplicate_schedule, "duplicates"),
        "unknown_relabelled_false": broken_threshold_fixture([], "unknown_relabelled_false")}
    return {"passed": not failures and not law_failures and progress["passed"]
            and all(row["detected"] for row in controls.values()),
            "exhaustive": True, "counts": counts, "failures": failures,
            "domain": {"replicas": 3, "facts": ["a", "b", "c", "d"], "threshold": 3,
                       "action_count": len(events), "state_count_formula": "16 ** 3",
                       "duplicates": "Arbitrary repetition is an idempotent self loop; no delivery-count bound.",
                       "schedules": "All finite paths in the entire reachable state graph; no depth cutoff.",
                       "pruning": "Exact equal triple-of-sets states only; no replica symmetry pruning."},
            "merge_laws": {"exhaustive": True, "domain": "all triples of the 16 four-fact subsets",
                           "triples": 4096, "laws": ["associativity", "commutativity", "idempotence", "inflation"],
                           "failures": law_failures},
            "progress_fixture": progress, "controls": controls,
            "liveness_assumptions": ["Three distinct facts must exist and be delivered or merged to each replica; permanent loss can leave unknown forever.",
                                     "These stable queries promise no freshness, common operation order, or negative answer."]}


# Epoch 0: three facts; epoch 1: one fact and a zero-data producer.
# Expected membership and final sequence lengths are authoritative environment inputs.
def manifests():
    return ({"A": ("a",), "B": ("b", "c")}, {"A": ("d",), "C": ()})


def completeness_events():
    return tuple([("data", 0, "A", 0, "a"), ("data", 0, "B", 0, "b"),
                  ("data", 0, "B", 1, "c"), ("seal", 0, "A", 1), ("seal", 0, "B", 2),
                  ("data", 1, "A", 0, "d"), ("seal", 1, "A", 1), ("seal", 1, "C", 0),
                  ("advance",)])


def completeness_initial():
    return (0, (), ())


def completeness_step(state, event, defect=""):
    epoch, stored_data, stored_seals = state
    if event[0] == "advance":
        if epoch == 1:
            return state
        return (1, (), ())
    if event[1] != epoch and defect != "stale_epoch":
        return state
    expected = manifests()[epoch]
    producer = event[2]
    if producer not in expected:
        return state
    data = dict(stored_data)
    seals = dict(stored_seals)
    if event[0] == "seal":
        if event[3] != len(expected[producer]):
            return state
        seals[producer] = event[3]
    elif event[3] < len(expected[producer]):
        # The stale-epoch control intentionally accepts old payloads in current slots.
        data[(producer, event[3])] = event[4]
    return (epoch, tuple(sorted(data.items())), tuple(sorted(seals.items())))


def completeness_query(state, defect=""):
    epoch, stored_data, stored_seals = state
    expected = manifests()[epoch]
    if defect == "missing_expected_producer":
        expected = {"A": expected["A"]}
    data, seals = dict(stored_data), dict(stored_seals)
    complete = all(producer in seals and seals[producer] == len(values)
                   for producer, values in expected.items())
    if defect != "seals_before_data":
        complete = complete and all((producer, sequence) in data
                                    for producer, values in expected.items()
                                    for sequence in range(len(values)))
    facts = set(data.values())
    if complete:
        return {"epoch": epoch, "threshold": len(facts) >= 3, "count": len(facts),
                "facts": sorted(facts), "complete": True}
    return {"epoch": epoch, "threshold": "true" if len(facts) >= 3 else "unknown",
            "count": "unknown", "facts": sorted(facts), "complete": False}


class CompletenessOracle:
    """A direct received-envelope ledger, not candidate sequence-index storage."""

    def __init__(self, epoch=0, envelopes=frozenset()):
        self.epoch, self.envelopes = epoch, envelopes

    def after(self, event):
        if event[0] == "advance":
            return CompletenessOracle(1, frozenset()) if self.epoch == 0 else self
        if event[1] != self.epoch:
            return self
        return CompletenessOracle(self.epoch, self.envelopes | {event})

    def answer(self):
        if self.epoch == 0:
            required = {("data", 0, "A", 0, "a"), ("data", 0, "B", 0, "b"),
                        ("data", 0, "B", 1, "c"), ("seal", 0, "A", 1), ("seal", 0, "B", 2)}
        else:
            required = {("data", 1, "A", 0, "d"), ("seal", 1, "A", 1), ("seal", 1, "C", 0)}
        facts = {event[4] for event in self.envelopes if event[0] == "data"}
        complete = required.issubset(self.envelopes)
        return {"epoch": self.epoch,
                "threshold": len(facts) >= 3 if complete else ("true" if len(facts) >= 3 else "unknown"),
                "count": len(facts) if complete else "unknown", "facts": sorted(facts),
                "complete": complete}


def explore_completeness(defect=""):
    initial = completeness_initial()
    pending = deque([(initial, CompletenessOracle())])
    parents = {initial: None}
    counts = {"states": 0, "transitions": 0, "duplicate_successors": 0,
              "epoch_zero_states": 0, "epoch_one_states": 0, "complete_states": 0,
              "seal_before_data_states": 0}
    while pending:
        state, oracle = pending.popleft()
        counts["states"] += 1
        counts["epoch_zero_states" if state[0] == 0 else "epoch_one_states"] += 1
        answer = completeness_query(state, defect)
        counts["complete_states"] += answer["complete"]
        counts["seal_before_data_states"] += bool(state[2]) and not answer["complete"]
        for event in completeness_events():
            following = completeness_step(state, event, defect)
            reference = oracle.after(event)
            counts["transitions"] += 1
            actual, expected = completeness_query(following, defect), reference.answer()
            if actual != expected:
                return {"exhaustive": False, "detected": True, "counts": counts,
                        "witness": path_to(parents, state, event), "actual": actual, "expected": expected}
            if following in parents:
                counts["duplicate_successors"] += 1
            else:
                parents[following] = (state, event)
                pending.append((following, reference))
    return {"exhaustive": True, "detected": False, "counts": counts}


def completeness_progress():
    # Every replica receives every envelope for its current epoch; seals lead data.
    state = [completeness_initial() for _ in range(3)]
    log = []
    for epoch in range(2):
        if epoch:
            state = [completeness_step(item, ("advance",)) for item in state]
        events = [event for event in completeness_events() if event[0] != "advance" and event[1] == epoch]
        events.sort(key=lambda event: event[0] != "seal")
        for recipient in range(3):
            for event in events:
                state[recipient] = completeness_step(state[recipient], event)
            log.append({"recipient": recipient, "epoch": epoch,
                        "answer": completeness_query(state[recipient])})
    expected = [{"epoch": 0, "threshold": True, "count": 3, "facts": ["a", "b", "c"], "complete": True},
                {"epoch": 1, "threshold": False, "count": 1, "facts": ["d"], "complete": True}]
    return {"passed": all(row["answer"] == expected[row["epoch"]] for row in log),
            "seals_delivered_before_data": True, "completed_replica_epochs": len(log), "answers": log}


def completeness_model():
    local = explore_completeness()
    controls = {defect: explore_completeness(defect)
                for defect in ("seals_before_data", "stale_epoch", "missing_expected_producer")}
    # Extend the earliest stale-state discrepancy to an unsafe definite answer.
    stale_witness = [("advance",), ("data", 0, "A", 0, "a"),
                     ("seal", 0, "A", 1), ("seal", 1, "C", 0)]
    state, oracle = completeness_initial(), CompletenessOracle()
    for event in stale_witness:
        state = completeness_step(state, event, "stale_epoch")
        oracle = oracle.after(event)
    actual, expected = completeness_query(state), oracle.answer()
    controls["stale_epoch"]["unsafe_definite_extension"] = {
        "witness": stale_witness, "actual": actual, "expected": expected,
        "detected": actual["complete"] and not expected["complete"]}
    progress = completeness_progress()
    states, edges = local["counts"]["states"], local["counts"]["transitions"]
    return {"passed": local["exhaustive"] and all(row["detected"] for row in controls.values()) and progress["passed"]
            and controls["stale_epoch"]["unsafe_definite_extension"]["detected"],
            "local_graph": local, "controls": controls, "progress_fixture": progress,
            "three_recipient_product": {
                "method": "Exact factorization: each asynchronous action affects one recipient only; no shared state or completeness-metadata merge.",
                "materialized_local_states": states, "materialized_local_edges": edges,
                "global_states": states ** 3, "global_labelled_edges_including_self_loops": 3 * edges * states ** 2,
                "global_graph_materialized": False, "symmetry_pruning": False,
                "coverage": "Each global recipient may independently adopt epoch 1 once; all interleavings and duplicate/self-loop edges are represented by the asynchronous product."},
            "domain": {"replicas": 3, "epochs": [0, 1],
                       "expected_producers": [{"A": 1, "B": 2}, {"A": 1, "C": 0}],
                       "events_per_recipient": len(completeness_events()),
                       "threshold": 3, "facts": ["a", "b", "c", "d"],
                       "epoch_adoption": "Authoritative local membership snapshot; future/stale envelopes are ignored and must be redelivered in their epoch.",
                       "complete": "All expected current-epoch producer seals AND every declared sequence slot received.",
                       "scope": "Separate finite completeness protocol; not a combined threshold/merge/epoch protocol. Cross-epoch data union and completeness-metadata gossip are outside the model."},
            "liveness_assumptions": ["Membership epochs and expected producers are established by a trusted authority; no Byzantine or lying producers.",
                                     "Final producer lengths are fixed by the manifest; dynamic seal lengths, crash recovery and unbounded membership churn are not modeled.",
                                     "Every current epoch data/seal is eventually redelivered after epoch adoption; a seal alone cannot make progress.",
                                     "No reclamation or authorization guarantee follows from completeness."]}


def unsafe_admin_step(state, event):
    following = list(state)
    if event[0] == "remove":
        _, replica, admin = event
        # Each local transaction is valid, even though the merged result may not be.
        if state[replica] == 0:
            following[replica] |= 1 << admin
    else:
        _, source, target = event
        following[target] |= state[source]
    return tuple(following)


def coordinated_step(state, event, defect=""):
    authority, replica_a, replica_b = state
    if event[0] == "request":
        _, _origin, admin = event
        token = 1 << admin
        if authority & token:
            return state, "already_removed"
        if authority != 0 or defect == "all_refuse":
            return state, "last_admin_refused"
        return (authority | token, replica_a, replica_b), "accepted"
    _, target = event
    replicas = [replica_a, replica_b]
    replicas[target] |= authority
    return (authority, *replicas), "synced"


def coordinated_reference(state, event):
    admins, local_a, local_b = state
    if event[0] == "request":
        name = ("A", "B")[event[2]]
        if name not in admins:
            return state, "already_removed"
        if len(admins) == 1:
            return state, "last_admin_refused"
        return (admins - {name}, local_a, local_b), "accepted"
    replicas = [local_a, local_b]
    replicas[event[1]] = admins
    return (admins, *replicas), "synced"


def coordinated_observation(state):
    return tuple(frozenset(name for i, name in enumerate(("A", "B")) if not mask & (1 << i))
                 for mask in state)


def admin_model():
    events = tuple([("remove", replica, admin) for replica in range(2) for admin in range(2)]
                   + [("merge", 0, 1), ("merge", 1, 0)])
    initial = (0, 0)
    parents, pending = {initial: None}, deque([initial])
    unsafe_counts = {"states": 0, "transitions": 0, "duplicate_successors": 0,
                     "invalid_states": 0, "converged_invalid_states": 0}
    witness = None
    while pending:
        state = pending.popleft()
        unsafe_counts["states"] += 1
        unsafe_counts["invalid_states"] += 3 in state
        unsafe_counts["converged_invalid_states"] += state == (3, 3)
        for event in events:
            following = unsafe_admin_step(state, event)
            unsafe_counts["transitions"] += 1
            if following == (3, 3) and witness is None:
                witness = path_to(parents, state, event)
            if following in parents:
                unsafe_counts["duplicate_successors"] += 1
            else:
                parents[following] = (state, event)
                pending.append(following)

    coordinated_events = tuple([("request", replica, admin) for replica in range(2) for admin in range(2)]
                               + [("sync", 0), ("sync", 1)])
    initial_coordinated = (0, 0, 0)
    pending = deque([(initial_coordinated, (frozenset(("A", "B")),) * 3)])
    visited = {initial_coordinated}
    counts = {"states": 0, "transitions": 0, "duplicate_successors": 0,
              "accepted_edges": 0, "refusal_edges": 0}
    failures = []
    while pending:
        state, reference = pending.popleft()
        counts["states"] += 1
        for event in coordinated_events:
            following, outcome = coordinated_step(state, event)
            expected, expected_outcome = coordinated_reference(reference, event)
            counts["transitions"] += 1
            counts["accepted_edges"] += outcome == "accepted"
            counts["refusal_edges"] += outcome == "last_admin_refused"
            if (coordinated_observation(following) != expected or outcome != expected_outcome
                    or 3 in following) and len(failures) < 8:
                failures.append({"state": state, "event": event, "actual": following,
                                 "expected": [sorted(value) for value in expected]})
            if following in visited:
                counts["duplicate_successors"] += 1
            else:
                visited.add(following)
                pending.append((following, expected))
    fixtures = []
    for first in range(2):
        state, outcomes = initial_coordinated, []
        schedule = [("request", 0, first), ("request", 1, 1 - first), ("sync", 0), ("sync", 1)]
        for event in schedule:
            state, outcome = coordinated_step(state, event)
            outcomes.append(outcome)
        fixtures.append({"schedule": schedule, "outcomes": outcomes, "final": state,
                         "passed": outcomes[:2] == ["accepted", "last_admin_refused"]
                         and state == (1 << first,) * 3})
    _, broken = coordinated_step(initial_coordinated, ("request", 0, 0), "all_refuse")
    controls = {"convergent_tombstones_violate_invariant": {
                    "detected": witness is not None, "witness": witness,
                    "final_tombstones": [3, 3], "remaining_admins": 0,
                    "converged": True},
                "coordinated_all_refuse": {"detected": broken != "accepted",
                                           "witness": [["request", 0, 0]],
                                           "actual": broken, "expected": "accepted"}}
    return {"passed": not failures and witness is not None and all(row["passed"] for row in fixtures),
            "unsafe_control": {"exhaustive": True, "counts": unsafe_counts},
            "coordinated_candidate": {"exhaustive": True, "counts": counts, "failures": failures},
            "controls": controls, "progress_fixtures": fixtures,
            "domain": "Two initial admins, two request origins/replicas; one serialized authoritative removal order; idempotent requests and replica sync. Fixed-point graph, no depth cutoff or symmetry pruning.",
            "liveness_assumptions": ["The authority remains reachable and serializes requests; partitions can block removal.",
                                     "Eventual sync is required for convergence. Stale replica authorization and authority failover are outside this model."]}


def run():
    threshold, completeness, admins = threshold_model(), completeness_model(), admin_model()
    return {"passed": all(row["passed"] for row in (threshold, completeness, admins)),
            "threshold": threshold, "completeness": completeness, "administration": admins}
