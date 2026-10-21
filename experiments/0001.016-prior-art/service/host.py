"""Internal child fixtures. A barrier drives real mmap/file I/O, never a sleep."""
# @ref LLP 0001.016#43-protocol-state-and-cancellation-outcomes — host retirement is distinct from logical close.
# @ref LLP 0001.016#44-failure-domains-must-isolate-the-state-they-abandon — broker outlives an abandoned worker.
import hashlib
import json
import mmap
import os
from pathlib import Path
import sys


def emit(value):
    print(json.dumps(value, separators=(",", ":")), flush=True)


def save(path, value):
    with path.open("w") as stream:
        json.dump(value, stream, sort_keys=True)
        stream.flush()
        os.fsync(stream.fileno())


def operation(arguments):
    backing, sink, audit_path, ledger = map(Path, arguments[:4])
    token, disconnect = arguments[4], arguments[5] == "disconnect"
    audit = {"pid": os.getpid(), "token": token, "events": []}
    with backing.open("rb") as source:
        mapping = mmap.mmap(source.fileno(), 0, access=mmap.ACCESS_READ)
        audit["initial_digest"] = hashlib.sha256(mapping).hexdigest()
        audit["payload_bytes"] = len(mapping)
        audit["events"].append("mapped")
        save(audit_path, audit)
        emit({"event": "ready", "pid": os.getpid(), "token": token,
              "bytes": len(mapping), "digest": audit["initial_digest"]})
        for line in sys.stdin:
            command = json.loads(line)["command"]
            if command == "cancel":
                # This declared host cannot cancel a submitted operation. It can
                # still read its mapped payload until the retirement barrier.
                emit({"event": "close_refused", "token": token, "reason": "busy"})
            elif command == "perform":
                if "commit" in audit["events"]:
                    raise RuntimeError("host perform repeated")
                payload = mapping[:]
                with sink.open("xb") as stream:
                    stream.write(payload)
                    stream.flush()
                    os.fsync(stream.fileno())
                record = {"token": token, "effect": 1, "bytes": len(payload),
                          "digest": hashlib.sha256(payload).hexdigest()}
                with ledger.open("a") as stream:
                    stream.write(json.dumps(record, sort_keys=True) + "\n")
                    stream.flush()
                    os.fsync(stream.fileno())
                audit["events"].append("commit")
                audit["committed_digest"] = record["digest"]
                save(audit_path, audit)
                if disconnect:
                    # The out-of-band audit knows about the commit; the caller
                    # receives EOF, never a completion result or commit proof.
                    break
                emit({"event": "result", "token": token, "payload_hex": payload.hex()})
            elif command == "retire":
                if "commit" not in audit["events"]:
                    raise RuntimeError("retirement before the declared work")
                mapping.close()
                audit["events"].append("mapping_closed")
                save(audit_path, audit)
                emit({"event": "retired", "token": token})
                return
            else:
                raise RuntimeError("unknown host command")
        mapping.close()
        audit["events"].append("mapping_closed")
        save(audit_path, audit)


def domain(arguments):
    audit_path, generation = Path(arguments[0]), int(arguments[1])
    state = {"left": 50, "right": 50}
    emit({"event": "domain_ready", "generation": generation, "pid": os.getpid()})
    for line in sys.stdin:
        message = json.loads(line)
        command = message["command"]
        if command == "read":
            emit({"event": "read", "generation": generation, "state": state})
        elif command == "callback":
            payload = bytes.fromhex(message["payload_hex"])
            emit({"event": "callback", "generation": generation, "state": state,
                  "token": message["token"], "digest": hashlib.sha256(payload).hexdigest()})
        elif command == "trap":
            state["left"] -= 10
            save(audit_path, {"pid": os.getpid(), "generation": generation,
                              "state_at_trap": state, "simulated_trap": True})
            emit({"event": "trap", "generation": generation})
            # A modeled Fire trap: no application cleanup or exception recovery.
            # This is not an attempted native corruption or memory-safety proof.
            os._exit(73)
        elif command == "stop":
            emit({"event": "stopped", "generation": generation})
            return
        else:
            raise RuntimeError("unknown domain command")


def main():
    mode, arguments = sys.argv[1], sys.argv[2:]
    if mode == "operation":
        operation(arguments)
    elif mode == "domain":
        domain(arguments)
    else:
        raise RuntimeError("internal fixture mode required")


if __name__ == "__main__":
    main()
