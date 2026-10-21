"""Independent replay of native evidence and the declared public observation relation."""
from collections import Counter

APP_KINDS = ("app", "listener", "capture", "app_payload", "capture_payload")
KINDS = (*APP_KINDS, "operation", "token", "backing", "backing_payload")


def inspect(events, case):
    failures = []
    checkpoints = []
    allocations = {}
    destroyed = set()
    live = Counter()
    sizes = Counter()
    opened = False
    generation = 0
    completion_allowed = False
    callbacks = 0
    active = False
    in_cleanup = False
    rounds = 0
    updates = 0
    owner_dropped = False
    seen = Counter()

    def require(ok, invariant, detail):
        if not ok:
            failures.append({"invariant": invariant, "detail": detail})

    require(bool(events) and events[0].get("event") == "begin", "evidence", "begin missing")
    require(bool(events) and events[-1].get("event") == "end", "evidence", "end missing")
    for index, event in enumerate(events):
        name = event["event"]
        seen[name] += 1
        where = f"event {index} ({name})"
        if name == "round":
            rounds += 1
            in_cleanup = False
            owner_dropped = False
        elif name == "allocate":
            ident, kind, count = event["id"], event["kind"], event["bytes"]
            require(ident not in allocations and kind in KINDS and count > 0,
                    "allocation_evidence", where)
            allocations[ident] = (kind, count)
            live[kind] += 1
            sizes[kind] += count
        elif name == "destructor":
            ident = event["id"]
            require(ident in allocations and ident not in destroyed,
                    "allocation_evidence", f"{where}: duplicate/unknown destructor")
            destroyed.add(ident)
        elif name == "free":
            ident, kind, count = event["id"], event["kind"], event["bytes"]
            require(allocations.get(ident) == (kind, count) and ident in destroyed,
                    "allocation_evidence", f"{where}: free without matched allocation/destructor")
            allocations.pop(ident, None)
            live[kind] -= 1
            sizes[kind] -= count
            require(live[kind] >= 0 and sizes[kind] >= 0, "allocation_evidence", where)
        elif name == "update":
            updates += 1
            require(event["replaced_expired"], "replacement_release", where)
        elif name == "open":
            generation += 1
            require(event["generation"] == generation and not opened,
                    "public_lifecycle", where)
            opened = True
        elif name == "close":
            require(opened, "public_lifecycle", where)
            opened = False
        elif name == "external_owner_dropped":
            owner_dropped = True
        elif name == "completion":
            require(event["current_generation"] == generation and event["open"] == opened,
                    "public_lifecycle", where)
            completion_allowed = opened and event["generation"] == generation
        elif name == "callback_enter":
            require(completion_allowed, "generation_fence", where)
            require(not active, "public_lifecycle", where)
            active = True
            callbacks += 1
        elif name == "notify":
            require(active, "public_lifecycle", where)
        elif name == "callback_return":
            require(active, "public_lifecycle", where)
            active = False
        elif name == "host_read":
            require(event["readable"] and event["checksum"] == 2048 * 7,
                    "backing_lifetime", where)
        elif name == "test_cleanup_begin":
            in_cleanup = True
        elif name == "checkpoint":
            point = event["name"]
            for kind in KINDS:
                require(event["live"].get(kind, 0) == live[kind] and
                        event["bytes"].get(kind, 0) == sizes[kind],
                        "allocation_evidence", f"{where}: {kind} counter mismatch")
            for kind in ("app", "listener", "capture", "backing"):
                require(event[kind + "_expired"] == (live[kind] == 0),
                        "weak_evidence", f"{where}: {kind} observer mismatch")
            if point == "subscribed":
                require(all(live[kind] == 1 for kind in KINDS), "subscribed_graph", where)
                require(all(event[edge] for edge in ("app_listener", "listener_capture", "capture_app")),
                        "subscribed_graph", f"{where}: real cycle missing")
                require(sizes["app_payload"] == 4096 and sizes["capture_payload"] == 1024,
                        "allocation_evidence", where)
            if point in ("after_close", "inside_callback", "after_callback"):
                require(owner_dropped and not opened and not in_cleanup,
                        "observation_order", where)
                require(not event["operation_application_path"], "operation_detached", where)
                if point == "inside_callback":
                    require(active and live["app"] == 1 and not event["app_expired"],
                            "active_stack_capture", where)
                    require(not event["listener_capture"], "cycle_unlinked", where)
                else:
                    require(all(live[kind] == 0 for kind in APP_KINDS), "application_reclaimed", where)
                pending = point == "inside_callback" or (point == "after_close" and case != "success")
                require(live["backing"] == int(pending) and
                        live["backing_payload"] == int(pending) and
                        sizes["backing_payload"] == (2048 if pending else 0),
                        "backing_lifetime", where)
            if point in ("before_test_cleanup", "after_reused_close"):
                require(not in_cleanup, "observation_order", where)
                require(all(live[kind] == 0 for kind in APP_KINDS), "application_reclaimed", where)
                require(live["backing"] == 0 and live["token"] == 0,
                        "retirement_release", where)
            if point == "drained":
                require(in_cleanup and all(live[kind] == 0 for kind in KINDS),
                        "drained_baseline", where)
            checkpoints.append({"name": point, "live": dict(event["live"]),
                                "bytes": dict(event["bytes"]),
                                "app_expired": event["app_expired"],
                                "operation_application_path": event["operation_application_path"]})
    expected_rounds = 32 if case == "repeated" else 1
    require(rounds == expected_rounds and updates == expected_rounds * 3, "case_coverage", "round/update count")
    expected_callbacks = 1 if case in ("success", "active_close", "stale_reuse") else 0
    require(callbacks == expected_callbacks and seen["notify"] == expected_callbacks,
            "public_output", f"expected {expected_callbacks} notifications, got {seen['notify']}")
    require(not active and not opened and not allocations, "final_baseline", "end state")
    for required in ("subscribed", "before_test_cleanup", "drained"):
        require(sum(p["name"] == required for p in checkpoints) == expected_rounds,
                "case_coverage", f"missing checkpoints: {required}")
    required_events = {
        "cancel_delayed": ("cancel_requested", "pending_progress"),
        "refusal": ("cancel_refused", "cleanup_refused", "pending_progress"),
        "stale_reuse": ("slot_reused",),
        "active_close": ("callback_enter", "callback_return"),
    }
    for required in required_events.get(case, ()):
        require(seen[required] > 0, "case_coverage", required)
    public_invariants = {"generation_fence", "public_lifecycle", "public_output"}
    return {"passed": not failures, "public_pass": not any(f["invariant"] in public_invariants for f in failures),
            "failures": failures, "rounds": rounds, "notifications": seen["notify"],
            "checkpoints": checkpoints,
            "allocation_count": seen["allocate"], "destructor_count": seen["destructor"]}
