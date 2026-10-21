#!/usr/bin/env python3
"""Run deterministic adapter interruption and finite persistence scenarios."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import selectors
import subprocess
import sys
import tempfile
import time

import model
import store


ROOT = Path(__file__).resolve().parent
PAYLOAD = model.PAYLOAD


def worker(args):
    counters = {"write_calls": 0, "fsync_calls": 0}
    native_write, native_sync = os.write, os.fsync

    def short_write(fd, data):
        counters["write_calls"] += 1
        return native_write(fd, data[:3])

    def fault_sync(fd):
        counters["fsync_calls"] += 1
        selected = counters["fsync_calls"] == args.sync_error_call
        if selected and args.sync_error_timing == "before":
            raise OSError("injected unsuccessful fsync before effect")
        native_sync(fd)
        if selected and args.sync_error_timing == "after":
            raise OSError("injected unsuccessful fsync after effect")

    if args.short_writes:
        os.write = short_write
    if args.sync_error_call:
        os.fsync = fault_sync

    def boundary(name):
        print(json.dumps({"event": name}), flush=True)
        if sys.stdin.readline().strip() != "continue":
            raise store.Interrupted("parent closed control pipe")
        if name == args.fault_at:
            if args.fault_kind == "error":
                raise OSError("injected boundary I/O error")
            raise store.Interrupted("injected cancellation")
    result = store.publish(args.directory, args.op_id, 1, PAYLOAD, boundary, args.racy)
    result["injection_counters"] = counters
    print(json.dumps({"result": result}), flush=True)


class Children:
    def __init__(self):
        self.jobs = []
        self.records = []

    def launch(self, directory, scenario, op_id="next", fault_at="", fault_kind="", racy=False,
               sync_error_call=0, sync_error_timing="before", short_writes=False):
        command = [sys.executable, str(ROOT / "run.py"), "--worker", "--directory", str(directory),
                   "--op-id", op_id, "--fault-at", fault_at, "--fault-kind", fault_kind]
        if racy:
            command.append("--racy")
        if sync_error_call:
            command.extend(["--sync-error-call", str(sync_error_call),
                            "--sync-error-timing", sync_error_timing])
        if short_writes:
            command.append("--short-writes")
        process = subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                   stderr=subprocess.PIPE, bufsize=0)
        record = {"pid": process.pid, "scenario": scenario, "command": command, "events": []}
        job = {"process": process, "record": record, "buffer": b""}
        self.jobs.append(job)
        self.records.append(record)
        return job

    def message(self, job):
        process = job["process"]
        with selectors.DefaultSelector() as selector:
            selector.register(process.stdout, selectors.EVENT_READ)
            deadline = time.monotonic() + 10
            while b"\n" not in job["buffer"]:
                remaining = deadline - time.monotonic()
                if remaining <= 0 or not selector.select(remaining):
                    raise RuntimeError("child control pipe exceeded 10s bound: " + str(process.pid))
                part = os.read(process.stdout.fileno(), 4096)
                if not part:
                    raise RuntimeError("child exited without protocol result: " + str(process.pid))
                job["buffer"] += part
        line, job["buffer"] = job["buffer"].split(b"\n", 1)
        message = json.loads(line)
        if "event" in message:
            job["record"]["events"].append(message["event"])
        return message

    def proceed(self, job):
        job["process"].stdin.write(b"continue\n")
        job["process"].stdin.flush()

    def until(self, job, boundary):
        while True:
            message = self.message(job)
            if message.get("event") == boundary:
                return
            if "result" in message:
                raise RuntimeError("child completed before barrier " + boundary)
            self.proceed(job)

    def finish(self, job, paused=False):
        if paused:
            self.proceed(job)
        while True:
            message = self.message(job)
            if "result" in message:
                self.reap(job)
                job["record"]["result"] = message["result"]
                return message["result"]
            self.proceed(job)

    def reap(self, job):
        process = job["process"]
        code = process.wait(timeout=10)
        job["record"]["exit_code"] = code
        stderr = process.stderr.read().decode(errors="replace")
        if stderr:
            job["record"]["stderr"] = stderr
        for stream in (process.stdin, process.stdout, process.stderr):
            stream.close()

    def kill(self, job):
        # Only this Popen's recorded PID is ever targeted.
        job["process"].kill()
        job["record"]["killed_by_parent"] = True
        self.reap(job)

    def close(self):
        for job in self.jobs:
            if "exit_code" not in job["record"]:
                if job["process"].poll() is None:
                    job["process"].kill()
                    job["record"]["killed_by_parent_cleanup"] = True
                self.reap(job)


def fixture(parent, name):
    directory = parent / name
    store.initialize(directory)
    result = store.publish(directory, "base", 0, model.OLD_PAYLOAD, lambda event: None)
    if result["outcome"] != "Durable":
        raise RuntimeError("fixture initialization failed: " + repr(result))
    return directory


def recovery(directory):
    return store.recover(lambda name: (directory / name).read_bytes())


def retry(directory):
    return store.publish(directory, "next", 1, PAYLOAD, lambda event: None)


def require(conditions, description, failures):
    if not all(conditions):
        failures.append(description)


def adapter_scenarios(parent, children, failures):
    interruptions = []
    errors = []
    for boundary in store.BOUNDARIES:
        directory = fixture(parent, "kill-" + boundary)
        job = children.launch(directory, "kill/" + boundary)
        children.until(job, boundary)
        children.kill(job)
        image = recovery(directory)
        expected_ids = ["base", "next"] if store.BOUNDARIES.index(boundary) >= 6 else ["base"]
        require([image["valid"], image.get("operation_ids") == expected_ids],
                "process interruption recovery at " + boundary, failures)
        replay = retry(directory)
        after = recovery(directory)
        require([replay["outcome"] == "Durable", after.get("revision") == 2,
                 after.get("operation_ids") == ["base", "next"]],
                "idempotent retry after kill at " + boundary, failures)
        interruptions.append({"boundary": boundary, "recovery": image,
                              "retry": replay, "after_retry": after,
                              "caller_without_reply": "OutcomeUnknown",
                              "harness_observed_publication": "RootVisible" if "next" in expected_ids else "NotPublished",
                              "meaning": "observed process death; OS caches survive"})
        for kind in ("error", "cancel"):
            directory = fixture(parent, kind + "-" + boundary)
            job = children.launch(directory, kind + "/" + boundary,
                                  fault_at=boundary, fault_kind=kind)
            result = children.finish(job)
            image = recovery(directory)
            expected = "OutcomeUnknown" if store.BOUNDARIES.index(boundary) >= 6 else "NotPublished"
            require([result["outcome"] == expected, image["valid"],
                     image.get("operation_ids") == expected_ids],
                    kind + " classification at " + boundary, failures)
            replay = retry(directory)
            after = recovery(directory)
            require([replay["outcome"] == "Durable", after.get("revision") == 2,
                     after.get("operation_ids") == ["base", "next"]],
                    "idempotent retry after " + kind + " at " + boundary, failures)
            errors.append({"boundary": boundary, "injection": kind,
                           "result": result, "recovery": image, "retry": replay,
                           "after_retry": after})
    directory = fixture(parent, "acknowledged")
    success = children.finish(children.launch(directory, "acknowledged"))
    require([success["outcome"] == "Durable", recovery(directory).get("revision") == 2],
            "ordinary acknowledged publication", failures)
    mismatch = store.publish(directory, "next", 1, b"different input", lambda event: None)
    require([mismatch["outcome"] == "Conflict"], "operation ID payload mismatch", failures)
    directory = fixture(parent, "historical-retry")
    retry(directory)
    later = store.publish(directory, "later", 2, b"later payload", lambda event: None)
    historical = retry(directory)
    require([later["outcome"] == "Durable", historical["outcome"] == "Durable",
             historical.get("retry") is True, recovery(directory).get("revision") == 3],
            "retained historical operation retry", failures)
    sync_errors = []
    for call in range(1, 5):
        for timing in ("before", "after"):
            directory = fixture(parent, "fsync-" + str(call) + "-" + timing)
            job = children.launch(directory, "fsync/" + str(call) + "/" + timing,
                                  sync_error_call=call, sync_error_timing=timing)
            result = children.finish(job)
            image = recovery(directory)
            require([result["outcome"] == ("OutcomeUnknown" if call == 4 else "NotPublished"),
                     image["valid"], image.get("revision") == (2 if call == 4 else 1)],
                    "unsuccessful fsync classification at call " + str(call) + "/" + timing, failures)
            replay = retry(directory)
            require([replay["outcome"] == "Durable", recovery(directory).get("revision") == 2],
                    "retry after unsuccessful fsync " + str(call) + "/" + timing, failures)
            sync_errors.append({"call": call, "timing": timing, "result": result,
                                "recovery": image, "retry": replay})
    directory = fixture(parent, "short-writes")
    short = children.finish(children.launch(directory, "short-writes", short_writes=True))
    require([short["outcome"] == "Durable", short["injection_counters"]["write_calls"] > 2,
             recovery(directory).get("revision") == 2], "real short-write completion", failures)
    return {"process_interruptions": interruptions, "injected_boundary_errors": errors,
            "simulated_fsync_error_returns": sync_errors, "short_writes": short,
            "acknowledged": success, "operation_id_input_mismatch": mismatch,
            "historical_retry": historical}


def competing_writers(parent, children, racy, failures):
    name = "racy_control" if racy else "serialized_candidate"
    directory = fixture(parent, name)
    first = children.launch(directory, name + "/writer-a", op_id="writer-a", racy=racy)
    children.until(first, "checked")
    second = children.launch(directory, name + "/writer-b", op_id="writer-b", racy=racy)
    if racy:
        # Both pass the same revision test before either is allowed to publish.
        children.until(second, "checked")
        first_result = children.finish(first, paused=True)
        second_result = children.finish(second, paused=True)
    else:
        children.until(second, "start")
        children.proceed(second)
        first_result = children.finish(first, paused=True)
        second_result = children.finish(second)
    image = recovery(directory)
    both_ack = first_result["outcome"] == second_result["outcome"] == "Durable"
    lost_ack = both_ack and image.get("operation_ids") != ["base", "writer-a", "writer-b"]
    if racy:
        require([lost_ack], "racy conditional publication control escaped detection", failures)
    else:
        require([first_result["outcome"] == "Durable", second_result["outcome"] == "Conflict",
                 image.get("operation_ids") == ["base", "writer-a"]],
                "serialized competing writers", failures)
    return {"variant": name, "writer_a": first_result, "writer_b": second_result,
            "recovery": image, "counterexample_detected": lost_ack}


def malformed_fixtures(parent, failures):
    results = []
    for variant in ("malformed_manifest", "missing_object", "corrupt_object", "duplicate_operation", "manifest_checksum"):
        directory = fixture(parent, variant)
        root = directory / "root"
        manifest = json.loads(root.read_bytes())
        path = directory / ("object-" + manifest["operations"][0]["object"])
        if variant == "malformed_manifest":
            root.write_bytes(b'{"operations":')
        elif variant == "missing_object":
            path.unlink()
        elif variant == "corrupt_object":
            path.write_bytes(b"bad bytes")
        elif variant == "duplicate_operation":
            manifest["operations"] *= 2
            manifest["revision"] = 2
            del manifest["checksum"]
            root.write_bytes(store.manifest_bytes(manifest))
        else:
            manifest["checksum"] = "0" * 64
            root.write_text(json.dumps(manifest))
        result = recovery(directory)
        require([not result["valid"]], "recovery accepted " + variant, failures)
        results.append({"fixture": variant, "recovery": result})
    return results


def filesystem(directory):
    report = {"path": str(directory), "type": "not detected"}
    mountinfo = Path("/proc/self/mountinfo")
    if mountinfo.exists():
        matches = []
        for line in mountinfo.read_text().splitlines():
            before, after = line.split(" - ", 1)
            fields = before.split()
            mount = fields[4].replace("\\040", " ")
            if str(directory) == mount or str(directory).startswith(mount.rstrip("/") + "/"):
                matches.append((len(mount), mount, fields[5], after.split()))
        if matches:
            _, mount, options, extra = max(matches)
            report.update(type=extra[0], mount=mount, mount_options=options,
                          super_options=extra[2])
    return report


def run(output):
    started = time.monotonic()
    children = Children()
    failures = []
    report = {"schema": 1, "lane": "durability", "parent_pid": os.getpid(),
              "host": {"platform": platform.platform(), "python": sys.version,
                       "logical_cpus": os.cpu_count(), "load_average": os.getloadavg()},
              "command": [sys.executable, *sys.argv],
              "source_sha256": {path.name: hashlib.sha256(path.read_bytes()).hexdigest()
                                for path in sorted(ROOT.iterdir()) if path.suffix in (".py", ".md")}}
    try:
        with tempfile.TemporaryDirectory(prefix="fire-durability-") as temporary:
            parent = Path(temporary).resolve()
            report["filesystem"] = filesystem(parent)
            report["adapter"] = adapter_scenarios(parent, children, failures)
            report["concurrency"] = [competing_writers(parent, children, racy, failures)
                                     for racy in (False, True)]
            report["recovery_refusals"] = malformed_fixtures(parent, failures)
            report["modeled_power_loss"] = model.run_models()
            variants = report["modeled_power_loss"]["variants"]
            require([variants[0]["failing_images"] == 0], "candidate persistence model failure", failures)
            for variant in variants[1:]:
                require([variant["failing_images"] > 0], "undetected control " + variant["variant"], failures)
            report["fixture_bytes_retained_before_cleanup"] = sum(
                path.stat().st_size for path in parent.rglob("*") if path.is_file())
    except Exception as error:
        failures.append(type(error).__name__ + ": " + str(error))
    finally:
        children.close()
        report["children"] = children.records
        report["elapsed_seconds_descriptive_only"] = time.monotonic() - started
        report["failures"] = failures
        report["passed"] = not failures
        Path(output).write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({"passed": report["passed"], "failures": failures,
                      "child_count": len(children.records), "output": str(output)}))
    return 0 if report["passed"] else 1


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", default="raw.json")
    parser.add_argument("--worker", action="store_true")
    parser.add_argument("--directory")
    parser.add_argument("--op-id", default="next")
    parser.add_argument("--fault-at", default="")
    parser.add_argument("--fault-kind", default="")
    parser.add_argument("--racy", action="store_true")
    parser.add_argument("--sync-error-call", type=int, default=0)
    parser.add_argument("--sync-error-timing", choices=("before", "after"), default="before")
    parser.add_argument("--short-writes", action="store_true")
    args = parser.parse_args()
    if args.worker:
        worker(args)
        return 0
    return run(args.output)


if __name__ == "__main__":
    sys.exit(main())
