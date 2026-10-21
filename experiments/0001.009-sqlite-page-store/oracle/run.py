#!/usr/bin/env python3
"""Bounded native page-store experiment; Python standard library only."""

import argparse
import collections
import gzip
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import signal
import sqlite3
import struct
import subprocess
import sys
import tempfile
import time

from model import FILES, PAGE, FormatError, crash_images, decode, decode_journal, fnv, image_key


NAMES = {"db": "store.db", "journal": "store.journal"}


def logical_fixture():
    """SQLite independently executes the overlapping transaction semantics."""
    connection = sqlite3.connect(":memory:")
    connection.execute("CREATE TABLE records (key INTEGER PRIMARY KEY, value INTEGER NOT NULL)")
    connection.executemany("INSERT INTO records VALUES (?, ?)", [(k, k * 10 + 1) for k in range(96)])
    connection.commit()
    old = connection.execute("SELECT key,value FROM records ORDER BY key").fetchall()
    connection.execute("BEGIN")
    connection.executemany("INSERT INTO records VALUES (?, ?)", [(k, k * 10 + 7) for k in range(96, 160)])
    connection.executemany("UPDATE records SET value=? WHERE key=?", [(k * 10 + 9, k) for k in range(16)])
    new = connection.execute("SELECT key,value FROM records ORDER BY key").fetchall()
    connection.rollback()
    assert connection.execute("SELECT key,value FROM records ORDER BY key").fetchall() == old
    connection.execute("BEGIN")
    connection.executemany("INSERT INTO records VALUES (?, ?)", [(k, k * 10 + 7) for k in range(96, 160)])
    connection.executemany("UPDATE records SET value=? WHERE key=?", [(k * 10 + 9, k) for k in range(16)])
    connection.commit()
    assert connection.execute("SELECT key,value FROM records ORDER BY key").fetchall() == new
    connection.close()
    return old, new


def snapshot(directory):
    return {f: (directory / NAMES[f]).read_bytes() if (directory / NAMES[f]).exists() else b"" for f in FILES}


def install(directory, images):
    directory.mkdir(parents=True, exist_ok=True)
    for file in FILES:
        (directory / NAMES[file]).write_bytes(images[file])


def read_trace(path):
    events = [json.loads(line) for line in path.read_text().splitlines() if line]
    for ordinal, event in enumerate(events, 1):
        if event.get("seq") != ordinal:
            raise ValueError("trace event sequence must be contiguous and start at one")
        if event.get("op") not in {"open", "read", "write", "stat", "truncate", "sync", "close", "ack"}:
            raise ValueError("unknown trace operation")
        if event["op"] == "write":
            payload = bytes.fromhex(event.get("data", ""))
            offset, length = event.get("offset"), event.get("length")
            if not isinstance(offset, int) or not isinstance(length, int) or offset < 0 or length < 0 or offset + length > 65536:
                raise ValueError("write exceeds declared image bound")
            if len(payload) != length or event.get("effect") != (length if event.get("applied") else 0):
                raise ValueError("trace write data, length, and actual effect disagree")
            if payload and not event.get("applied"):
                raise ValueError("trace contains unapplied write data")
        if event["op"] == "truncate":
            length = event.get("length")
            if not isinstance(length, int) or not 0 <= length <= 65536:
                raise ValueError("truncate exceeds declared image bound")
            if event.get("effect") != (length if event.get("applied") else 0):
                raise ValueError("trace truncate length and effect disagree")
        if event["op"] == "sync" and not event.get("ok", True) and "applied" not in event:
            raise ValueError("failed sync must declare whether the fsync took effect")
    return events


class Campaign:
    def __init__(self, args):
        self.args = args
        self.output = Path(args.output).resolve()
        self.output.mkdir(parents=True, exist_ok=False)
        self.work = self.output / "work"
        self.work.mkdir()
        self.failures = []
        self.counts = collections.Counter()
        self.commands = gzip.open(self.output / "commands.jsonl.gz", "wt")
        self.results = gzip.open(self.output / "cases.jsonl.gz", "wt")
        self.schedules = gzip.open(self.output / "schedules.jsonl.gz", "wt")
        self.faulttraces = gzip.open(self.output / "fault-traces.jsonl.gz", "wt")
        self.bootstrap = gzip.open(self.output / "bootstrap-states.jsonl.gz", "wt")
        self.child_count = 0
        self.old, self.new = logical_fixture()
        self.metadata = {
            "platform": platform.platform(), "python": sys.version, "sqlite": sqlite3.sqlite_version,
            "binary": str(args.binary), "binary_sha256": hashlib.sha256(Path(args.binary).read_bytes()).hexdigest(),
            "seed": args.seed, "timeout_seconds": args.timeout,
            "source_sha256": {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in Path(__file__).parent.glob("*.py")},
            "model": "per-file-fsync; pending mutations lost/full/reverse/one-only; 512-byte prefix/suffix/single-sector and declared byte cuts",
            "byte_cuts": [0, 1, 7, 8, 15, 16, 31, 32, 55, 56, 63, 64, "half", "end-1", "end"],
            "limitations": ["finite schedules, not arbitrary torn-byte combinations", "not physical power-loss qualification", "no Fire compiler or Fire speed claim",
                            "failed initial bootstrap may be replaced in the isolated fixture; this is not same-file repair"],
        }
        self.save("metadata.json", self.metadata)
        self.save("sqlite-fixture.json", {"old": self.old, "new": self.new})

    def save(self, name, value):
        (self.output / name).write_text(json.dumps(value, indent=2) + "\n")

    def call(self, command, directory=None, extra=(), trace=None, crash=False):
        directory = self.work if directory is None else directory
        argv = [str(self.args.binary), "--dir", str(directory), "--command", command, "--seed", str(self.args.seed)] + list(extra)
        if trace is not None:
            argv += ["--trace", str(trace)]
        started = time.monotonic()
        process = subprocess.Popen(argv, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        self.child_count += 1
        number = self.child_count
        self.commands.write(json.dumps({"event": "launch", "id": number, "pid": process.pid, "argv": argv}) + "\n")
        self.commands.flush()
        timed_out = False
        killed = False
        if crash:
            deadline = started + self.args.timeout
            while time.monotonic() < deadline:
                waited, status = os.waitpid(process.pid, os.WNOHANG | os.WUNTRACED)
                if waited:
                    if os.WIFSTOPPED(status):
                        os.kill(process.pid, signal.SIGKILL)
                        killed = True
                    else:
                        process.returncode = os.waitstatus_to_exitcode(status)
                    break
                time.sleep(0.005)
        try:
            stdout, stderr = process.communicate(timeout=max(0.01, self.args.timeout - (time.monotonic() - started)))
        except subprocess.TimeoutExpired:
            timed_out = True
            os.kill(process.pid, signal.SIGKILL)
            stdout, stderr = process.communicate()
        report = None
        try:
            report = json.loads(stdout)
        except (ValueError, TypeError):
            pass
        result = {"id": number, "pid": process.pid, "exit": process.returncode, "timeout": timed_out,
                  "killed": killed, "seconds": time.monotonic() - started, "stdout": stdout, "stderr": stderr, "report": report}
        self.commands.write(json.dumps({"event": "exit", **result}) + "\n")
        self.commands.flush()
        return result

    def record(self, category, name, errors, detail=None, directory=None):
        self.counts[category + ".tested"] += 1
        if errors:
            self.counts[category + ".failed"] += 1
            entry = {"category": category, "case": name, "errors": errors, "detail": detail}
            self.failures.append(entry)
            failure = self.output / "failures" / f"{len(self.failures):05d}"
            failure.mkdir(parents=True)
            (failure / "failure.json").write_text(json.dumps(entry, indent=2) + "\n")
            if directory and directory.exists():
                for file in directory.iterdir():
                    if file.is_file():
                        shutil.copy2(file, failure / file.name)
        self.results.write(json.dumps({"category": category, "case": name, "errors": errors, "detail": detail}) + "\n")
        self.results.flush()

    def state_errors(self, result, allowed, require_ok=True, directory=None):
        errors = []
        report = result.get("report")
        if result["timeout"]:
            errors.append("subprocess timeout")
        if not isinstance(report, dict):
            return errors + ["missing JSON report"]
        if require_ok and (not report.get("ok") or result["exit"] != 0):
            errors.append("native operation did not succeed")
        if report.get("ok"):
            try:
                rows = decode(snapshot(directory or self.work)["db"])
                if rows not in allowed:
                    errors.append("independent decoded rows outside allowed transaction states")
                native_rows = [tuple(row) for row in report.get("rows", [])]
                if native_rows != rows:
                    errors.append("native rows disagree with independent bytes")
            except (FormatError, ValueError, struct.error) as error:
                errors.append(str(error))
        resources = report.get("resources")
        if not isinstance(resources, dict):
            errors.append("missing resource accounting")
        else:
            for name, value in resources.items():
                if isinstance(value, (int, float)) and value != 0:
                    errors.append(f"resource not released: {name}={value}")
        if report.get("cleanup_retry_error", "OK") != "OK":
            errors.append("same-process cleanup retry failed after fault cleared")
        initial_resources = report.get("initial_resources", {})
        if any(initial_resources.values()) and report.get("cleanup_error") == "OK":
            errors.append("cleanup reported success while retaining resources")
        return errors

    def baseline(self):
        initial = self.call("init", trace=self.output / "init.jsonl")
        self.record("baseline", "init", self.state_errors(initial, [self.old]), {"command": initial["id"]}, self.work)
        self.base = snapshot(self.work)
        for f in FILES:
            (self.output / ("initial-" + NAMES[f])).write_bytes(self.base[f])
        update = self.call("transact", trace=self.output / "transact.jsonl")
        self.record("baseline", "transact", self.state_errors(update, [self.new]), {"command": update["id"]}, self.work)
        self.final = snapshot(self.work)
        for f in FILES:
            (self.output / ("final-" + NAMES[f])).write_bytes(self.final[f])
        self.trace = read_trace(self.output / "transact.jsonl")
        modeled = next(images for schedule, images in crash_images(self.base, self.trace, only_final=True) if schedule["schedule"] == "all")
        self.record("trace-consistency", "transaction", [] if modeled == self.final else ["modeled final volatile files disagree with actual native files"])
        self.record("trace-consistency", "transaction-ack", [] if sum(e["op"] == "ack" and e.get("ok") for e in self.trace) == 1 else ["successful transaction must trace exactly one acknowledgement"])
        self.baseline_reports = {"init": initial["report"], "transact": update["report"]}
        hot, hot_schedule = None, None
        for schedule, images in crash_images(self.base, self.trace):
            if schedule["schedule"] != "all":
                continue
            try:
                if images["journal"] and decode_journal(images["journal"]) == self.old and decode(images["db"]) == self.new:
                    hot, hot_schedule = images, schedule
            except FormatError:
                pass
        if hot is None:
            self.record("baseline", "hot-journal", ["no independently valid rollback snapshot"])
            hot = dict(self.base)
        self.hot = hot
        self.save("hot-source.json", hot_schedule)
        for f in FILES:
            (self.output / ("hot-" + NAMES[f])).write_bytes(hot[f])
        install(self.work, hot)
        recovery = self.call("recover", trace=self.output / "recovery.jsonl")
        self.record("baseline", "recovery", self.state_errors(recovery, [self.old]), {"command": recovery["id"]}, self.work)
        self.baseline_reports["recover"] = recovery["report"]
        self.recovery_trace = read_trace(self.output / "recovery.jsonl")
        modeled = next(images for schedule, images in crash_images(hot, self.recovery_trace, only_final=True) if schedule["schedule"] == "all")
        self.record("trace-consistency", "recovery", [] if modeled == snapshot(self.work) else ["modeled recovery files disagree with actual native files"])
        install(self.work, self.base)
        rollback = self.call("rollback", trace=self.output / "rollback.jsonl")
        self.record("baseline", "rollback", self.state_errors(rollback, [self.old]), {"command": rollback["id"]}, self.work)
        self.baseline_reports["rollback"] = rollback["report"]
        self.rollback_trace = read_trace(self.output / "rollback.jsonl")
        rollback_final = snapshot(self.work)
        for f in FILES:
            (self.output / ("rollback-final-" + NAMES[f])).write_bytes(rollback_final[f])
        modeled = next(images for schedule, images in crash_images(self.base, self.rollback_trace, only_final=True) if schedule["schedule"] == "all")
        self.record("trace-consistency", "rollback", [] if modeled == rollback_final else ["modeled rollback files disagree with actual native files"])
        self.record("trace-consistency", "rollback-no-ack", [] if not any(e["op"] == "ack" for e in self.rollback_trace) else ["rollback must never acknowledge a commit"])
        self.save("baseline-reports.json", self.baseline_reports)

    def enumerate(self, initial, trace, label):
        unique = {}
        schedule_count = 0
        for schedule, images in crash_images(initial, trace):
            key = image_key(images)
            if key not in unique:
                unique[key] = {"images": images, "ack": schedule["ack"], "example": schedule}
            unique[key]["ack"] |= schedule["ack"]
            self.schedules.write(json.dumps({"trace": label, "image": key, **schedule}) + "\n")
            schedule_count += 1
        self.schedules.flush()
        return unique, {"event_prefixes": len(trace) + 1, "schedules": schedule_count, "unique_images": len(unique)}

    def crashes(self, unique, label, control=False, old_only=False):
        detected = 0
        for number, (key, case) in enumerate(unique.items()):
            install(self.work, case["images"])
            result = self.call("recover")
            allowed = [self.old] if old_only or label == "recovery" else ([self.new] if case["ack"] else [self.old, self.new])
            errors = self.state_errors(result, allowed)
            if control:
                detected += bool(errors)
                if errors and detected == 1:
                    witness = self.output / ("control-witness-" + label)
                    install(witness, case["images"])
                    (witness / "result.json").write_text(json.dumps({"errors": errors, "example": case["example"], "image": key, "result": result}, indent=2) + "\n")
                self.results.write(json.dumps({"category": "control-image", "case": label + ":" + key, "detected": bool(errors), "errors": errors,
                                               "command": result["id"], "ack": case["ack"], "example": case["example"]}) + "\n")
            else:
                if errors:
                    for f in FILES:
                        (self.work / ("input-" + NAMES[f])).write_bytes(case["images"][f])
                self.record("crash-" + label, key, errors, {"command": result["id"], "ack": case["ack"], "example": case["example"]}, self.work)
            if number % 250 == 0:
                print(json.dumps({"progress": label, "completed": number, "total": len(unique)}), flush=True)
        return detected

    def faults(self):
        coverage = {}
        for command in ("init", "transact", "recover", "rollback"):
            for kind in ("alloc", "io"):
                if command == "init":
                    for p in self.work.iterdir():
                        p.unlink()
                else:
                    install(self.work, self.hot if command == "recover" else self.base)
                probe = self.call(command, extra=["--fault-kind", kind, "--fault-at", "0"])
                report = probe.get("report") or {}
                count = report.get("fault", {}).get("count", 0)
                expected = self.new if command == "transact" else self.old
                self.record("fault-probe", command + ":" + kind, self.state_errors(probe, [expected]), {"command": probe["id"], "count": count}, self.work)
                coverage[command + ":" + kind] = count
                if not isinstance(count, int) or count < 1:
                    self.record("fault-coverage", command + ":" + kind, ["missing positive baseline site count"], report)
                    continue
                for persistent in (False, True):
                    for site in range(1, count + 1):
                        if command == "init":
                            for p in self.work.iterdir():
                                p.unlink()
                        else:
                            install(self.work, self.hot if command == "recover" else self.base)
                        trace = self.work / "fault.jsonl"
                        extra = ["--fault-kind", kind, "--fault-at", str(site)] + (["--persistent"] if persistent else [])
                        result = self.call(command, extra=extra, trace=trace)
                        native = result.get("report") or {}
                        errors = self.state_errors(result, [self.old] if command in ("recover", "rollback") else [self.old, self.new], require_ok=False)
                        if not native.get("fault", {}).get("triggered"):
                            errors.append("requested observed fault site not reached")
                        events = read_trace(trace) if trace.exists() else []
                        self.faulttraces.write(json.dumps({"command": result["id"], "initial": command, "events": events}) + "\n")
                        self.faulttraces.flush()
                        original_trace = trace.read_bytes() if trace.exists() else b""
                        acknowledged = any(e["op"] == "ack" for e in events)
                        if command == "rollback" and acknowledged:
                            errors.append("explicit rollback traced a commit acknowledgement")
                        after_effect = sum(e["op"] == "sync" and not e.get("ok", True) and e.get("applied", False) for e in events)
                        self.counts["after-effect-sync.observed"] += after_effect
                        if native.get("ok") and command == "transact":
                            acknowledged = True
                        recovery = self.call("recover")
                        bootstrap_recreated = False
                        if command == "init":
                            reopened = recovery.get("report") or {}
                            errors += self.state_errors(recovery, [[], self.old], require_ok=False)
                            if reopened.get("ok"):
                                errors += self.state_errors(recovery, [[], self.old])
                            if not reopened.get("ok") or not reopened.get("rows"):
                                self.bootstrap.write(json.dumps({"command": result["id"], "reopen": recovery["id"], "images": {f: value.hex() for f, value in snapshot(self.work).items()}}) + "\n")
                                self.bootstrap.flush()
                                for f in FILES:
                                    (self.work / NAMES[f]).unlink(missing_ok=True)
                                bootstrap_recreated = True
                                self.counts["bootstrap.recreated"] += 1
                                recovery = self.call("init")
                        allowed = [self.old] if command in ("init", "recover", "rollback") else ([self.new] if acknowledged else [self.old, self.new])
                        errors += self.state_errors(recovery, allowed)
                        self.record("fault", f"{command}-{kind}-{site}-{'persistent' if persistent else 'once'}", errors,
                                    {"command": result["id"], "reopen": recovery["id"], "fault": native.get("fault"), "ack": acknowledged,
                                     "initial_resources": native.get("initial_resources"), "cleanup_retry_error": native.get("cleanup_retry_error"),
                                     "after_effect_sync_errors": after_effect, "bootstrap_recreated": bootstrap_recreated}, self.work)
                        if command in ("transact", "rollback") and any(e.get("site") == "journal-clear-sync" and not e.get("ok", True) and e.get("applied") for e in events):
                            label = f"{'rollback-' if command == 'rollback' else ''}uncertain-clear-{kind}-{site}-{persistent}"
                            unique, summary = self.enumerate(self.base, events, label)
                            self.save(label + "-counts.json", summary)
                            self.crashes(unique, label, old_only=command == "rollback")
                        if command != "init":
                            fixture = self.hot if command == "recover" else self.base
                            for schedule, images in crash_images(fixture, events, only_final=True):
                                if schedule["prefix"] != len(events) or schedule["schedule"] not in ("lost", "all", "reverse"):
                                    continue
                                install(self.work, images)
                                modeled = self.call("recover")
                                if command in ("recover", "rollback"):
                                    expected = [self.old]
                                else:
                                    expected = [self.new] if acknowledged else [self.old, self.new]
                                (self.work / "fault.jsonl").write_bytes(original_trace)
                                self.record("fault-crash", f"{command}-{kind}-{site}-{persistent}-{schedule['schedule']}", self.state_errors(modeled, expected),
                                            {"source_command": result["id"], "command": modeled["id"], "schedule": schedule}, self.work)
        self.save("fault-coverage.json", coverage)
        if not self.counts["after-effect-sync.observed"]:
            self.record("fault-coverage", "after-effect-sync", ["no after-effect fsync error was observed"])

    def malformed(self, label="native"):
        fixtures = []
        base = self.base["db"]

        def changed(name, offset, payload, repair=True):
            image = bytearray(base)
            image[offset:offset + len(payload)] = payload
            if repair:
                start = (offset // PAGE) * PAGE
                struct.pack_into("<Q", image, start + 504, fnv(image[start:start + 504]))
            fixtures.append((name, {"db": bytes(image), "journal": b""}, True))

        fixtures += [("short-db", {"db": base[:511], "journal": b""}, True),
                     ("trailing-byte", {"db": base + b"x", "journal": b""}, True),
                     ("above-page-limit", {"db": base.ljust(33 * PAGE, b"\0"), "journal": b""}, True)]
        changed("checksum", 500, b"\1", False)
        changed("magic", 0, b"BADSTORE")
        changed("version", 8, struct.pack("<I", 2))
        changed("page-count-small", 12, struct.pack("<I", 2))
        changed("page-count-large", 12, struct.pack("<I", 33))
        changed("record-count", 16, struct.pack("<I", 999))
        changed("metadata-reserved", 20, b"\1")
        changed("root-type", PAGE, struct.pack("<H", 3))
        changed("root-capacity-zero", PAGE + 2, struct.pack("<H", 0))
        changed("root-capacity-over", PAGE + 2, struct.pack("<H", 31))
        changed("root-child-outside", PAGE + 24, struct.pack("<I", 32))
        changed("root-child-alias", PAGE + 40, base[PAGE + 24:PAGE + 28])
        changed("root-separator", PAGE + 16, struct.pack("<Q", (1 << 64) - 1))
        changed("root-reserved", PAGE + 28, b"\1")
        leaf = struct.unpack_from("<I", base, PAGE + 24)[0] * PAGE
        changed("leaf-type", leaf, struct.pack("<H", 3))
        changed("leaf-capacity", leaf + 2, struct.pack("<H", 31))
        changed("leaf-chain-cycle", leaf + 4, struct.pack("<I", leaf // PAGE))
        changed("leaf-duplicate", leaf + 32, base[leaf + 16:leaf + 24])
        changed("leaf-reserved", leaf + 8, b"\1")
        for name, images, reject in list(fixtures):
            try:
                decode(images["db"])
                self.record("fixture", name, ["independent malformed fixture was accepted"])
            except FormatError:
                pass
        for length in (1, 7, 8, 16, 55, 56, 63):
            fixtures.append((f"incomplete-journal-{length}", {"db": base, "journal": self.hot["journal"][:length]}, False))
        for name, offset, payload in (("journal-body-checksum", 70, b"\xff"),
                                      ("journal-body-short", None, None),
                                      ("journal-size-bound", 8, struct.pack("<Q", 1 << 40))):
            journal = bytearray(self.hot["journal"])
            if offset is None:
                journal = journal[:-1]
            else:
                journal[offset:offset + len(payload)] = payload
                if offset < 56:
                    struct.pack_into("<Q", journal, 56, fnv(journal[:56]))
            fixtures.append((name, {"db": base, "journal": bytes(journal)}, True))
        for name, images, reject in fixtures:
            install(self.work, images)
            result = self.call("recover")
            report = result.get("report") or {}
            if reject:
                errors = self.state_errors(result, [self.old], require_ok=False)
                if report.get("ok"):
                    errors.append("native accepted malformed independent bytes")
                if report.get("error") != "FORMAT":
                    errors.append("malformed input did not return FORMAT")
                if result["exit"] < 0 or result["timeout"]:
                    errors.append("malformed input trapped or timed out")
                if snapshot(self.work)["db"] != images["db"]:
                    errors.append("refused malformed input mutated database")
            else:
                errors = self.state_errors(result, [self.old])
            self.record("malformed-" + label, name, errors, {"command": result["id"], "expected_rejection": reject}, self.work)

    def access(self, label="native"):
        install(self.work, self.base)
        result = self.call("selftest")
        report = result.get("report") or {}
        checks = report.get("selftest", {})
        errors = []
        if result["exit"] != 0 or not report.get("ok") or result["timeout"]:
            errors.append("native selftest failed")
        if not checks:
            errors.append("missing selftest results")
        if isinstance(checks, dict):
            errors.extend(f"selftest {name} failed" for name, value in checks.items() if isinstance(value, bool) and not value)
            if checks.get("failed", 0) != 0 or checks.get("passed", 0) != 16:
                errors.append("selftest passed/failed totals invalid")
        errors += self.state_errors(result, [self.old])
        self.record("access-" + label, "candidate", errors, {"command": result["id"], "checks": checks}, self.work)
        for bug in ("stale-slot", "alias"):
            install(self.work, self.base)
            result = self.call("selftest", extra=["--bug", bug])
            report = result.get("report") or {}
            detected = result["exit"] != 0 and not report.get("ok") and report.get("error") == "STATE" and report.get("selftest", {}).get("failed", 0) > 0
            self.record("access-control-" + label, bug, [] if detected else ["seeded access defect escaped selftest"],
                        {"command": result["id"], "detected": detected}, self.work)

    def kills(self):
        # Unlike reconstructed storage images this kills the actual stopped
        # native process. OS page cache survives, so this is not power loss.
        for command, trace, initial in (("transact", self.trace, self.base), ("recover", self.recovery_trace, self.hot),
                                        ("rollback", self.rollback_trace, self.base)):
            sites = [index + 1 for index, event in enumerate(trace) if event["op"] in ("write", "truncate", "sync", "ack")]
            for site in sites:
                install(self.work, initial)
                result = self.call(command, extra=["--stop-after", str(site)], crash=True)
                errors = [] if result["killed"] and result["exit"] == -signal.SIGKILL else ["native did not stop at selected boundary for SIGKILL"]
                reopen = self.call("recover")
                acknowledged = any(e["op"] == "ack" for e in trace[:site])
                allowed = [self.old] if command in ("recover", "rollback") else ([self.new] if acknowledged else [self.old, self.new])
                errors += self.state_errors(reopen, allowed)
                self.record("process-kill", command + ":" + str(site), errors, {"command": result["id"], "pid": result["pid"], "reopen": reopen["id"], "ack": acknowledged}, self.work)

    def controls(self):
        for bug in ("missing-journal-sync", "missing-db-sync"):
            install(self.work, self.base)
            trace_path = self.output / (bug + ".jsonl")
            result = self.call("transact", extra=["--bug", bug], trace=trace_path)
            errors = []
            if not (result.get("report") or {}).get("ok"):
                errors.append("control did not execute transaction")
            if trace_path.exists():
                unique, summary = self.enumerate(self.base, read_trace(trace_path), bug)
                detected = self.crashes(unique, bug, control=True)
            else:
                detected, summary = 0, {}
            if detected == 0:
                errors.append("oracle did not detect seeded durability defect")
            self.record("control", bug, errors, {"detected_images": detected, **summary})
        bug = "rollback-after-uncertain-clear"
        target = None
        io_ops = {"open", "read", "write", "stat", "truncate", "sync", "close"}
        count = 0
        for event in self.trace:
            count += event["op"] in io_ops
            if event.get("site") == "journal-clear-sync":
                target = count
                break
        errors = []
        if target is None:
            self.record("control", bug, ["no journal-clear-sync target in successful trace"])
            return
        install(self.work, self.base)
        path = self.output / (bug + ".jsonl")
        result = self.call("transact", extra=["--bug", bug, "--fault-kind", "io", "--fault-at", str(target)], trace=path)
        report = result.get("report") or {}
        if not report.get("fault", {}).get("triggered") or report.get("fault", {}).get("site") != "journal-clear-sync":
            errors.append("mutant did not trigger intended clear-sync fault")
        events = read_trace(path) if path.exists() else []
        if not any(e.get("site") == "journal-clear-sync" and not e.get("ok", True) and e.get("applied") for e in events):
            errors.append("mutant lacks after-effect clear-sync error")
        unique, summary = self.enumerate(self.base, events, bug)
        detected = self.crashes(unique, bug, control=True)
        if not detected:
            errors.append("oracle did not detect unsafe rollback after uncertain clear")
        self.record("control", bug, errors, {"command": result["id"], "fault_at": target, "detected_images": detected, **summary})

    def finish(self):
        summary = {"counts": dict(self.counts), "failures": self.failures, "child_processes": self.child_count,
                   "ok": not self.failures and not self.args.enumerate_only, "complete": not self.args.enumerate_only,
                   "all_controls_detected": self.counts["control.tested"] == 3 and not self.counts["control.failed"]
                   and self.counts["access-control-native.tested"] == 2 and not self.counts["access-control-native.failed"],
                   "limits": self.metadata["limitations"]}
        self.save("observations.json", summary)
        self.commands.close()
        self.results.close()
        self.schedules.close()
        self.faulttraces.close()
        self.bootstrap.close()
        shutil.rmtree(self.work)
        print(json.dumps({"ok": summary["ok"], "counts": summary["counts"], "failures": len(self.failures), "output": str(self.output)}), flush=True)
        return 0 if not self.failures else 1


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--timeout", type=float, default=10)
    parser.add_argument("--seed", type=int, default=1927)
    parser.add_argument("--sanitizer-binary", type=Path)
    parser.add_argument("--enumerate-only", action="store_true")
    parser.add_argument("--self-check", action="store_true")
    args = parser.parse_args()
    if args.self_check:
        self_check()
        return 0
    if not args.binary or not args.output:
        parser.error("--binary and --output are required")
    args.binary = args.binary.resolve()
    campaign = Campaign(args)

    def stage(label, function):
        try:
            return function()
        except Exception as error:
            campaign.record("harness", label, [f"{type(error).__name__}: {error}"])
            return None

    baseline = stage("baseline", lambda: (campaign.baseline(), True)[1])
    if baseline:
        planned = {}
        for label, initial, trace in (("transaction", campaign.base, campaign.trace), ("recovery", campaign.hot, campaign.recovery_trace),
                                      ("rollback", campaign.base, campaign.rollback_trace)):
            enumerated = stage("enumerate-" + label, lambda: campaign.enumerate(initial, trace, label))
            if enumerated:
                unique, counts = enumerated
                planned[label] = counts
                campaign.save("model-counts.json", planned)
                print(json.dumps({"model_counts": {label: counts}}), flush=True)
                if not args.enumerate_only:
                    stage("crashes-" + label, lambda: campaign.crashes(unique, label, old_only=label == "rollback"))
        if not args.enumerate_only:
            for label, function in (("faults", campaign.faults), ("controls", campaign.controls), ("malformed", campaign.malformed),
                                    ("access", campaign.access), ("kills", campaign.kills)):
                stage(label, function)
            if args.sanitizer_binary:
                optimized = args.binary
                args.binary = args.sanitizer_binary.resolve()
                campaign.metadata["sanitizer_binary_sha256"] = hashlib.sha256(args.binary.read_bytes()).hexdigest()
                campaign.save("metadata.json", campaign.metadata)
                stage("malformed-sanitizer", lambda: campaign.malformed("sanitizer"))
                stage("access-sanitizer", lambda: campaign.access("sanitizer"))
                args.binary = optimized
    return campaign.finish()


def self_check():
    old, new = logical_fixture()
    assert len(old) == 96 and len(new) == 160 and new[0] == (0, 9)
    pages = [bytearray(PAGE) for _ in range(3)]
    pages[0][:8] = b"FPGSTORE"
    struct.pack_into("<III", pages[0], 8, 1, 3, 1)
    struct.pack_into("<HH", pages[1], 0, 2, 1)
    struct.pack_into("<QI", pages[1], 16, 7, 2)
    struct.pack_into("<HH", pages[2], 0, 1, 1)
    struct.pack_into("<QQ", pages[2], 16, 7, 71)
    for page in pages:
        struct.pack_into("<Q", page, 504, fnv(page[:504]))
    valid = b"".join(pages)
    assert decode(valid) == [(7, 71)]
    malformed = bytearray(valid)
    malformed[0] ^= 1
    try:
        decode(malformed)
        raise AssertionError("bad checksum accepted")
    except FormatError:
        pass
    initial = {"db": b"old", "journal": b""}
    trace = [{"op": "write", "file": "db", "offset": 0, "data": b"new".hex(), "ok": True},
             {"op": "sync", "file": "db", "ok": False, "applied": True}, {"op": "ack", "ok": True}]
    images = list(crash_images(initial, trace))
    assert any(s["prefix"] == 1 and i["db"] == b"old" for s, i in images)
    assert all(i["db"] == b"new" for s, i in images if s["prefix"] >= 2)
    assert all(s["ack"] == (s["prefix"] == 3) for s, _ in images)
    assert images[0][1] == initial, "yielded prefix must not mutate during later fsync replay"
    print(json.dumps({"self_check": "passed", "sqlite_old": len(old), "sqlite_new": len(new), "model_schedules": len(images)}))


if __name__ == "__main__":
    raise SystemExit(main())
