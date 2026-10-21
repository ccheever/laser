"""History and external-file predicates; no adapter transition code is imported."""
# @ref LLP 0001.016#43-protocol-state-and-cancellation-outcomes — externally checked delivery and retirement facts.
# @ref LLP 0001.016#44-failure-domains-must-isolate-the-state-they-abandon — reject surviving access to damaged state.
from collections import Counter
import hashlib


def inspect(history, fixtures, hosts, launches, expected, post_drain, domain_audits):
    violations = []

    def reject(code, witness):
        violations.append({"code": code, "witness": witness})

    results = {event["token"]: event["step"] for event in history if event["event"] == "host_result"}
    retired = {event["token"]: event["step"] for event in history if event["event"] == "host_exit"}
    fences = [event for event in history if event["event"] in ("logical_close", "revocation")]
    deliveries = [event for event in history if event["event"] == "delivery"]
    observed = Counter()
    for event in deliveries:
        token = event["source_token"]
        observed[token] += 1
        if token != event["target_token"]:
            reject("identity", event)
        if token not in results or results[token] >= event["step"]:
            reject("wrong_order", event)
        if any(fence["step"] < event["step"] for fence in fences):
            reject("unauthorized_delivery", event)
        if token not in fixtures or bytes.fromhex(event["payload_hex"]) != fixtures[token]:
            reject("payload", event)
    for token, count in observed.items():
        if count > 1:
            reject("duplicate_delivery", {"token": token, "count": count})
    if observed != Counter(expected["deliveries"]):
        reject("progress_or_delivery_set", {"expected": expected["deliveries"], "observed": dict(observed)})

    for event in history:
        if event["event"] in ("lease_release", "backing_reuse"):
            if event["token"] not in retired or event["step"] < retired[event["token"]]:
                reject("premature_reuse", event)
        if event["event"] == "checkpoint" and event["host_alive"] and not event["parent_mapping_open"]:
            reject("premature_reuse", event)
        if event["event"] == "submit" and event.get("retry_of"):
            unknown = [item for item in history if item["event"] == "outcome_unknown" and
                       item["token"] == event["retry_of"] and item["step"] < event["step"]]
            if unknown:
                reject("blind_retry", {"unknown": unknown[0], "retry": event})

    commit_count = 0
    for token, host in hosts.items():
        audit = host["audit"]
        if audit.get("pid") != host["pid"] or audit.get("token") != token:
            reject("host_evidence", {"token": token, "audit": audit})
        if audit.get("initial_digest") != hashlib.sha256(fixtures[token]).hexdigest():
            reject("host_evidence", {"token": token, "reason": "initial mapping digest"})
        events = audit.get("events", [])
        if events != ["mapped", "commit", "mapping_closed"]:
            reject("host_evidence", {"token": token, "events": events})
        if host["sink_bytes"] != fixtures[token]:
            reject("payload", {"token": token, "expected_digest": hashlib.sha256(fixtures[token]).hexdigest(),
                               "actual_digest": hashlib.sha256(host["sink_bytes"]).hexdigest()})
        if host["ledger_record_count"] != 1:
            reject("host_evidence", {"token": token, "ledger_record_count": host["ledger_record_count"]})
        commit_count += host["ledger_record_count"]
    if commit_count != expected["commits"]:
        reject("effect_count", {"expected": expected["commits"], "actual": commit_count})
    unknowns = [event["token"] for event in history if event["event"] == "outcome_unknown"]
    if unknowns != expected.get("unknowns", []):
        reject("outcome", {"expected_unknowns": expected.get("unknowns", []), "actual_unknowns": unknowns})

    invalid = {event["generation"]: event["step"] for event in history if event["event"] == "domain_trap"}
    for event in history:
        if event["event"] in ("application_access", "callback_dispatch"):
            generation = event["generation"]
            if generation in invalid and event["step"] > invalid[generation]:
                reject("damaged_access", event)
            state = event.get("state")
            if state and state["left"] + state["right"] != 100:
                reject("damaged_state", event)
    if expected.get("isolated"):
        if len(domain_audits) != 1 or domain_audits[0].get("state_at_trap") != {"left": 40, "right": 50}:
            reject("trap_evidence", domain_audits)
        for required in ("reentry_refused", "callback_domain_refused", "restart"):
            if not any(event["event"] == required for event in history):
                reject("failure_progress", {"missing": required})
        fresh = [event for event in history if event["event"] == "application_access" and event["generation"] == 2]
        if not fresh or fresh[-1].get("state") != {"left": 50, "right": 50}:
            reject("failure_progress", {"fresh_access": fresh})
        checkpoints = [event for event in history if event["event"] == "checkpoint" and
                       event["name"] == "pending_host_after_application_trap"]
        if len(checkpoints) != 1 or not checkpoints[0]["host_alive"] or not checkpoints[0]["parent_mapping_open"]:
            reject("failure_progress", {"pending_at_trap": checkpoints})
        first_ready = next((event["step"] for event in history if event["event"] == "host_ready"), None)
        first_result = results.get("op-1")
        first_trap = invalid.get(1)
        if None in (first_ready, first_result, first_trap) or not first_ready < first_trap < first_result:
            reject("failure_progress", {"ready": first_ready, "trap": first_trap, "result": first_result})
        callbacks = [event for event in history if event["event"] == "callback_dispatch" and event["generation"] == 2]
        if len(callbacks) != 1 or callbacks[0].get("digest") != hashlib.sha256(fixtures["op-2"]).hexdigest():
            reject("failure_progress", {"fresh_callbacks": callbacks})

    for launch in launches:
        if launch.get("returncode") != launch["expected_returncode"] or not launch.get("reaped"):
            reject("child_cleanup", launch)
        if launch.get("forced_termination"):
            reject("child_cleanup", launch)
    if post_drain["retained_payload_bytes"] or post_drain["unreaped_children"] or post_drain["open_parent_mappings"]:
        reject("resource_cleanup", post_drain)
    if post_drain["fd_delta"] not in (None, 0):
        reject("resource_cleanup", post_drain)
    return violations
