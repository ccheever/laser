#!/usr/bin/env python3
"""Deterministic process-host lifecycle experiment; stdlib, no installations."""
# @ref LLP 0001.016#43-protocol-state-and-cancellation-outcomes — real pending mapped payload and independent outcomes.
# @ref LLP 0001.016#44-failure-domains-must-isolate-the-state-they-abandon — coarse worker/broker failure comparison.
import argparse
from collections import Counter
import hashlib
import json
import mmap
import os
from pathlib import Path
import platform
import resource
import select
import subprocess
import sys
import tempfile
import time
import traceback

import oracle
from protocol import Guarded, Owned


ROOT = Path(__file__).resolve().parent
WATCHDOG_SECONDS = 10
PAYLOAD = bytes(range(256)) * 16 + b"\x00service-retirement\xff\r\n"
FRESH_PAYLOAD = b"fresh\x00" + bytes(reversed(range(256))) * 4


def fd_count():
    for directory in (Path("/proc/self/fd"), Path("/dev/fd")):
        if directory.is_dir():
            return len(list(directory.iterdir()))
    return None


class Child:
    def __init__(self, rig, arguments, kind, expected=0):
        self.rig = rig
        argv = [sys.executable, "-u", str(ROOT / "host.py"), *map(str, arguments)]
        self.process = subprocess.Popen(argv, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                        stderr=subprocess.PIPE)
        self.record = {"pid": self.process.pid, "argv": argv, "kind": kind,
                       "expected_returncode": expected, "reaped": False,
                       "stdin_bytes": 0, "stdout_bytes": 0}
        rig.launches.append(self.record)
        rig.children.append(self)
        rig.log("child_launch", pid=self.process.pid, kind=kind)

    def send(self, command, **facts):
        data = (json.dumps({"command": command, **facts}) + "\n").encode()
        self.process.stdin.write(data)
        self.process.stdin.flush()
        self.record["stdin_bytes"] += len(data)

    def receive(self):
        # Timeout bounds a failed experiment; message barriers choose order.
        readable, _, _ = select.select([self.process.stdout], [], [], WATCHDOG_SECONDS)
        if not readable:
            raise TimeoutError(f"child {self.process.pid} did not reach its barrier")
        line = self.process.stdout.readline()
        self.record["stdout_bytes"] += len(line)
        return json.loads(line) if line else None

    def reap(self):
        if self.record["reaped"]:
            return
        try:
            returncode = self.process.wait(timeout=WATCHDOG_SECONDS)
        except subprocess.TimeoutExpired:
            self.record["forced_termination"] = True
            self.process.kill()
            returncode = self.process.wait(timeout=WATCHDOG_SECONDS)
        self.record["returncode"] = returncode
        self.record["reaped"] = True
        self.record["stderr"] = self.process.stderr.read().decode(errors="replace")
        for stream in (self.process.stdin, self.process.stdout, self.process.stderr):
            stream.close()
        self.rig.log("child_exit", pid=self.process.pid, returncode=returncode)


class Rig:
    def __init__(self, directory):
        self.directory = directory
        self.history, self.launches, self.children = [], [], []
        self.fixtures, self.operations = {}, {}
        self.copy_counts = Counter()
        self.peak_retained = 0
        self.domain_audits = []
        self.fd_before = fd_count()

    def log(self, event, **facts):
        self.history.append({"step": len(self.history), "event": event, **facts})

    def retained(self):
        return sum(len(op["mapping"]) for op in self.operations.values() if not op["mapping"].closed)

    def start_operation(self, payload, disconnect=False, retry_of=None):
        token = f"op-{len(self.operations) + 1}"
        directory = self.directory / token
        directory.mkdir()
        backing, sink, audit = (directory / name for name in ("backing.bin", "sink.bin", "audit.json"))
        backing.write_bytes(payload)
        self.copy_counts["source_into_backing_bytes"] += len(payload)
        stream = backing.open("r+b")
        mapping = mmap.mmap(stream.fileno(), 0)
        stream.close()
        self.fixtures[token] = payload
        self.log("submit", token=token, bytes=len(payload), retry_of=retry_of)
        child = Child(self, ["operation", backing, sink, audit, self.directory / "ledger.jsonl", token,
                             "disconnect" if disconnect else "normal"], "host_operation")
        self.operations[token] = {"child": child, "mapping": mapping, "backing": backing,
                                  "sink": sink, "audit_path": audit}
        ready = child.receive()
        if ready is None or ready.get("event") != "ready":
            raise RuntimeError("host did not establish mapping barrier")
        self.log("host_ready", token=token, **{key: ready[key] for key in ("pid", "bytes", "digest")})
        self.peak_retained = max(self.peak_retained, self.retained())
        return token

    def cancel(self, token):
        child = self.operations[token]["child"]
        child.send("cancel")
        response = child.receive()
        if response is None or response.get("event") != "close_refused":
            raise RuntimeError("host close-refusal barrier missing")
        self.log("host_close_refused", token=token, reason=response["reason"])
        return response

    def perform(self, token):
        child = self.operations[token]["child"]
        child.send("perform")
        response = child.receive()
        if response is None:
            self.log("outcome_unknown", token=token, reason="disconnect_before_result")
            return None
        if response.get("event") != "result" or response.get("token") != token:
            raise RuntimeError("invalid host result")
        payload = bytes.fromhex(response["payload_hex"])
        self.copy_counts["result_payload_received_bytes"] += len(payload)
        self.log("host_result", token=token, payload_hex=payload.hex())
        return payload

    def drain(self, token, disconnected=False):
        child = self.operations[token]["child"]
        if not disconnected:
            child.send("retire")
            response = child.receive()
            if response != {"event": "retired", "token": token}:
                raise RuntimeError("retirement acknowledgment missing")
            self.log("mapping_close_ack", token=token)
        child.reap()
        # OS exit, in addition to the host's named acknowledgment, is the
        # observation supporting local reuse for this coarse process fixture.
        self.log("host_exit", token=token, pid=child.process.pid,
                 returncode=child.record["returncode"], retirement_basis="process_exit")

    def release(self, token):
        mapping = self.operations[token]["mapping"]
        if not mapping.closed:
            mapping.close()
            self.log("lease_release", token=token)

    def release_and_reuse(self, token):
        self.release(token)
        payload = self.fixtures[token]
        replacement = bytes(value ^ 0xff for value in payload)
        with self.operations[token]["backing"].open("r+b") as stream:
            stream.write(replacement)
            stream.flush()
            os.fsync(stream.fileno())
        self.log("backing_reuse", token=token, bytes=len(replacement))

    def checkpoint(self, token, name):
        op = self.operations[token]
        self.log("checkpoint", token=token, name=name, retained_payload_bytes=self.retained(),
                 parent_mapping_open=not op["mapping"].closed,
                 host_alive=op["child"].process.poll() is None)

    def deliver(self, source, target, payload):
        self.log("delivery", source_token=source, target_token=target, payload_hex=payload.hex())

    def cleanup(self):
        for child in self.children:
            if not child.record["reaped"]:
                if child.process.poll() is None:
                    child.record["forced_termination"] = True
                    child.process.kill()
                child.reap()
        for token in self.operations:
            self.release(token)

    def evidence(self):
        ledger_path = self.directory / "ledger.jsonl"
        ledger = [json.loads(line) for line in ledger_path.read_text().splitlines()] if ledger_path.exists() else []
        hosts = {}
        for token, op in self.operations.items():
            sink_bytes = op["sink"].read_bytes() if op["sink"].exists() else b""
            audit = json.loads(op["audit_path"].read_text()) if op["audit_path"].exists() else {}
            hosts[token] = {"pid": op["child"].process.pid, "audit": audit, "sink_bytes": sink_bytes,
                            "ledger_record_count": sum(row["token"] == token for row in ledger)}
            if "commit" in audit.get("events", []):
                self.copy_counts["host_mapping_read_bytes"] += audit["payload_bytes"]
                self.copy_counts["host_sink_write_bytes"] += audit["payload_bytes"]
        fd_after = fd_count()
        post_drain = {"retained_payload_bytes": self.retained(),
                      "open_parent_mappings": sum(not op["mapping"].closed for op in self.operations.values()),
                      "unreaped_children": sum(not child.record["reaped"] for child in self.children),
                      "fd_before": self.fd_before, "fd_after": fd_after,
                      "fd_delta": None if self.fd_before is None or fd_after is None else fd_after - self.fd_before}
        return hosts, ledger, post_drain


class DomainBroker:
    """All public application entries route through the surviving broker."""
    def __init__(self, rig):
        self.rig = rig
        self.workers = {}
        self.invalid = set()
        self.current = None

    def start(self):
        generation = len(self.workers) + 1
        path = self.rig.directory / f"domain-{generation}.json"
        worker = Child(self.rig, ["domain", path, generation], "application_domain",
                       expected=73 if generation == 1 else 0)
        ready = worker.receive()
        if ready != {"event": "domain_ready", "generation": generation, "pid": worker.process.pid}:
            raise RuntimeError("domain initialization failed")
        self.workers[generation] = (worker, path)
        self.current = generation
        if generation > 1:
            self.rig.log("restart", generation=generation, trusted_input={"left": 50, "right": 50})
        # This integer is an explicit old-handle generation, not a heap alias.
        return generation

    def admitted(self, generation, refusal):
        if generation != self.current or generation in self.invalid:
            self.rig.log(refusal, generation=generation, reason="invalidated_domain")
            return False
        return True

    def read(self, generation):
        if not self.admitted(generation, "reentry_refused"):
            return None
        worker, _ = self.workers[generation]
        worker.send("read")
        response = worker.receive()
        if response is None or response.get("event") != "read" or response.get("generation") != generation:
            raise RuntimeError("domain read barrier missing")
        self.rig.log("application_access", generation=generation, state=response["state"])
        return response["state"]

    def callback(self, generation, token, payload):
        if not self.admitted(generation, "callback_domain_refused"):
            return False
        worker, _ = self.workers[generation]
        worker.send("callback", token=token, payload_hex=payload.hex())
        response = worker.receive()
        if response is None or response.get("event") != "callback" or response.get("token") != token or response.get("generation") != generation:
            raise RuntimeError("domain callback barrier missing")
        if response.get("digest") != hashlib.sha256(payload).hexdigest():
            raise RuntimeError("domain callback payload changed")
        self.rig.log("callback_dispatch", generation=generation, token=token,
                     state=response["state"], digest=response["digest"])
        return True

    def trap(self, generation):
        if not self.admitted(generation, "reentry_refused"):
            raise RuntimeError("trap submitted to invalid handle")
        worker, path = self.workers[generation]
        worker.send("trap")
        if worker.receive() != {"event": "trap", "generation": generation}:
            raise RuntimeError("trap barrier missing")
        worker.reap()
        self.invalid.add(generation)
        self.rig.domain_audits.append(json.loads(path.read_text()))
        self.rig.log("domain_trap", generation=generation, boundary="application_process", pid=worker.process.pid)

    def stop(self, generation):
        worker, _ = self.workers[generation]
        worker.send("stop")
        if worker.receive() != {"event": "stopped", "generation": generation}:
            raise RuntimeError("domain shutdown missing")
        worker.reap()


def finish(rig, adapter, token):
    payload = rig.perform(token)
    if payload is not None:
        adapter.result(token, payload)
    rig.drain(token, disconnected=payload is None)
    adapter.retired(token)
    return payload


def lifecycle(rig, arm, scenario, policy):
    adapter = Owned(rig) if arm == "owned" else Guarded(rig, policy)
    token = adapter.submit(PAYLOAD, disconnect=scenario == "disconnect")
    expected = {"deliveries": [token], "commits": 1}
    if scenario == "wrong_order":
        adapter.callback(token, PAYLOAD)
    elif scenario in ("late_close", "close_refusal", "premature_reuse"):
        adapter.close()
        rig.checkpoint(token, "after_refused_close_before_host_completion")
        if scenario == "close_refusal":
            if adapter.submit(FRESH_PAYLOAD) is not None:
                raise RuntimeError("closed subscription unexpectedly submitted")
        expected["deliveries"] = []
    elif scenario == "revocation":
        adapter.revoke()
        if adapter.submit(FRESH_PAYLOAD) is not None:
            raise RuntimeError("revoked subscription unexpectedly submitted")
        expected["deliveries"] = []
    if scenario == "disconnect":
        payload = rig.perform(token)
        if payload is not None:
            raise RuntimeError("disconnect fixture returned a result")
        rig.drain(token, disconnected=True)
        adapter.retired(token)
        expected["deliveries"] = []
        expected["unknowns"] = [token]
        if policy == "blind_retry":
            retry = adapter.submit(PAYLOAD, retry_of=token)
            finish(rig, adapter, retry)
        return expected
    payload = rig.perform(token)
    adapter.result(token, payload)
    if scenario == "duplicate":
        adapter.callback(token, payload)
    rig.drain(token)
    adapter.retired(token)
    if scenario == "stale_generation":
        fresh = adapter.submit(FRESH_PAYLOAD)
        adapter.callback(token, payload)
        rig.checkpoint(fresh, "after_old_callback_new_host_pending")
        finish(rig, adapter, fresh)
        expected = {"deliveries": [token, fresh], "commits": 2}
    return expected


def failure(rig, isolated):
    # The broker owns the pending host lease in both arms. Only application
    # state and callback destinations differ; an external commit is not undone.
    adapter = Guarded(rig)
    token = adapter.submit(PAYLOAD)
    if isolated:
        broker = DomainBroker(rig)
        stale_handle = broker.start()
        broker.trap(stale_handle)
        rig.checkpoint(token, "pending_host_after_application_trap")
        if broker.read(stale_handle) is not None:
            raise RuntimeError("stale application reentry admitted")
        payload = rig.perform(token)
        if broker.callback(stale_handle, token, payload):
            raise RuntimeError("callback entered abandoned worker")
        rig.drain(token)
        adapter.retired(token)
        fresh_handle = broker.start()
        broker.read(fresh_handle)
        if broker.read(stale_handle) is not None:
            raise RuntimeError("old handle entered restarted generation")
        fresh = adapter.submit(FRESH_PAYLOAD)
        fresh_payload = rig.perform(fresh)
        if broker.callback(fresh_handle, fresh, fresh_payload):
            adapter.result(fresh, fresh_payload)
        rig.drain(fresh)
        adapter.retired(fresh)
        broker.stop(fresh_handle)
        return {"deliveries": [fresh], "commits": 2, "isolated": True}
    state = {"left": 50, "right": 50}
    try:
        state["left"] -= 10
        raise RuntimeError("simulated Fire trap")
    except RuntimeError:
        rig.log("domain_trap", generation=1, boundary="task_exception_only")
    rig.checkpoint(token, "pending_host_after_application_trap")
    rig.log("application_access", generation=1, state=dict(state))
    payload = rig.perform(token)
    rig.log("callback_dispatch", generation=1, token=token, state=dict(state))
    adapter.result(token, payload)
    rig.drain(token)
    adapter.retired(token)
    return {"deliveries": [], "commits": 1}


def run_case(name, arm, scenario, policy="safe", detects=()):
    start_wall, start_cpu = time.perf_counter_ns(), time.process_time_ns()
    child_before = resource.getrusage(resource.RUSAGE_CHILDREN)
    with tempfile.TemporaryDirectory(prefix="fire-service-") as temporary:
        rig = Rig(Path(temporary))
        error = None
        expected = {"deliveries": [], "commits": 0}
        try:
            expected = failure(rig, scenario == "isolated") if scenario in ("isolated", "task_only") else lifecycle(rig, arm, scenario, policy)
        except Exception:
            error = traceback.format_exc()
        finally:
            rig.cleanup()
        hosts, ledger, post_drain = rig.evidence()
        check_wall, check_cpu = time.perf_counter_ns(), time.process_time_ns()
        violations = oracle.inspect(rig.history, rig.fixtures, hosts, rig.launches, expected,
                                    post_drain, rig.domain_audits)
        oracle_wall_ms = (time.perf_counter_ns() - check_wall) / 1e6
        oracle_cpu_ms = (time.process_time_ns() - check_cpu) / 1e6
        codes = {row["code"] for row in violations}
        forbidden_control_failures = {"child_cleanup", "resource_cleanup", "host_evidence", "trap_evidence"}
        passed = error is None and (not violations if not detects else
                                   set(detects) <= codes and not (codes & forbidden_control_failures))
        raw_hosts = {token: {**{key: value for key, value in host.items() if key != "sink_bytes"},
                             "sink_bytes": len(host["sink_bytes"]),
                             "sink_hex": host["sink_bytes"].hex(),
                             "sink_digest": hashlib.sha256(host["sink_bytes"]).hexdigest()}
                     for token, host in hosts.items()}
        child_after = resource.getrusage(resource.RUSAGE_CHILDREN)
        temporary_files = list(Path(temporary).rglob("*"))
        result = {"name": name, "arm": arm, "scenario": scenario, "policy": policy,
                  "kind": "unsafe_control" if detects else "candidate", "passed": passed,
                  "expected_control_violations": list(detects), "violations": violations,
                  "error": error, "expectation": expected, "history": rig.history,
                  "fixtures": {token: {"bytes": len(payload), "sha256": hashlib.sha256(payload).hexdigest()}
                               for token, payload in rig.fixtures.items()},
                  "hosts": raw_hosts, "ledger": ledger, "launches": rig.launches,
                  "domain_audits": rig.domain_audits, "peak_retained_payload_bytes": rig.peak_retained,
                  "post_drain": post_drain, "known_payload_copies": dict(rig.copy_counts),
                  "oracle_wall_ms": oracle_wall_ms, "oracle_cpu_ms": oracle_cpu_ms,
                  "temporary_storage_before_removal": {"files": sum(path.is_file() for path in temporary_files),
                                                        "bytes": sum(path.stat().st_size for path in temporary_files if path.is_file())},
                  "wall_ms": (time.perf_counter_ns() - start_wall) / 1e6,
                  "runner_cpu_ms": (time.process_time_ns() - start_cpu) / 1e6,
                  "children_user_cpu_ms": (child_after.ru_utime - child_before.ru_utime) * 1000,
                  "children_system_cpu_ms": (child_after.ru_stime - child_before.ru_stime) * 1000}
    result["temporary_directory_removed"] = not Path(temporary).exists()
    result["passed"] = result["passed"] and result["temporary_directory_removed"]
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    if not args.output.is_absolute():
        parser.error("--output must be an absolute new file path")
    args.output.parent.mkdir(parents=True, exist_ok=True)
    try:
        output = args.output.open("x")
    except FileExistsError:
        parser.error("--output already exists; previous evidence is never overwritten")
    started = time.perf_counter_ns()
    cases = []
    scenarios = ("valid", "wrong_order", "duplicate", "late_close", "close_refusal",
                 "revocation", "stale_generation", "premature_reuse", "disconnect")
    with output:
        for arm in ("guarded", "owned"):
            for scenario in scenarios:
                case = run_case(f"{arm}_{scenario}", arm, scenario)
                cases.append(case)
                print(json.dumps({"case": case["name"], "passed": case["passed"],
                                  "violations": len(case["violations"])}), flush=True)
        controls = (
            ("wrong_order", "ignore_order", ("wrong_order",)),
            ("duplicate", "duplicate_delivery", ("duplicate_delivery",)),
            ("late_close", "late_delivery", ("unauthorized_delivery",)),
            ("close_refusal", "drop_refused_owner", ("premature_reuse", "payload")),
            ("revocation", "ignore_revocation", ("unauthorized_delivery",)),
            ("stale_generation", "ignore_generation", ("identity",)),
            ("premature_reuse", "release_on_close", ("premature_reuse", "payload")),
            ("disconnect", "blind_retry", ("blind_retry", "effect_count")),
        )
        for scenario, policy, detects in controls:
            case = run_case(f"control_{policy}", "guarded", scenario, policy, detects)
            cases.append(case)
            print(json.dumps({"case": case["name"], "passed": case["passed"],
                              "violations": len(case["violations"])}), flush=True)
        cases.append(run_case("isolated_worker_broker", "isolated_worker_broker", "isolated"))
        cases.append(run_case("control_task_only_continuation", "task_only", "task_only",
                              detects=("damaged_access", "damaged_state")))
        launches = [launch for case in cases for launch in case["launches"]]
        summary = {"cases": len(cases), "candidate_cases": sum(case["kind"] == "candidate" for case in cases),
                   "unsafe_controls": sum(case["kind"] == "unsafe_control" for case in cases),
                   "passed_cases": sum(case["passed"] for case in cases),
                   "failed_cases": [case["name"] for case in cases if not case["passed"]],
                   "launched_children": len(launches), "reaped_children": sum(row["reaped"] for row in launches),
                   "wall_ms": (time.perf_counter_ns() - started) / 1e6}
        result = {"experiment": "LLP 0001.016 B service lifecycle and failure", "schema": 1,
                  "passed": all(case["passed"] for case in cases), "summary": summary,
                  "runner_pid": os.getpid(), "python": sys.version, "platform": platform.platform(),
                  "source_sha256": {path.name: hashlib.sha256(path.read_bytes()).hexdigest()
                                    for path in sorted(ROOT.glob("*.py"))},
                  "source_lines": {path.name: len(path.read_text().splitlines()) for path in sorted(ROOT.glob("*.py"))},
                  "repair_cost": {"status": "not_measured", "reason": "policy mutations are declared controls, not timed human or agent repairs"},
                  "watchdog_seconds": WATCHDOG_SECONDS,
                  "progress_assumptions": ["one slot; FIFO local command pipes; reliable local filesystem",
                                           "host progresses when perform/retire is admitted; no cancellation guarantee",
                                           "OS schedules each child within a watchdog; timeout is failure"],
                  "scope": "incumbent CPython/POSIX mmap and process fixture; modeled Fire trap and runtime ownership, no Fire compiler or native safety proof",
                  "cases": cases}
        json.dump(result, output, indent=2, sort_keys=True)
        output.write("\n")
        output.flush()
        os.fsync(output.fileno())
    print(json.dumps(summary, sort_keys=True), flush=True)
    return 0 if result["passed"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
