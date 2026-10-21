"""Bounded POSIX publication adapter; deliberately not a production store."""
import fcntl
import hashlib
import json
import os
from pathlib import Path
import tempfile


BOUNDARIES = (
    "object_write", "object_sync", "object_link", "object_dirsync",
    "root_temp_write", "root_temp_sync", "root_replace", "root_dirsync", "ack",
)


class Interrupted(Exception):
    pass


def encode(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":")).encode()


def manifest_bytes(value):
    checksum = hashlib.sha256(encode(value)).hexdigest()
    return encode(dict(value, checksum=checksum))


def sync_dir(directory):
    fd = os.open(directory, os.O_RDONLY | getattr(os, "O_DIRECTORY", 0))
    try:
        os.fsync(fd)
    finally:
        os.close(fd)


def write_all(fd, data):
    # Real short writes must not publish a partially initialized record.
    remaining = memoryview(data)
    while remaining:
        count = os.write(fd, remaining)
        if count <= 0:
            raise OSError("write made no progress")
        remaining = remaining[count:]


def initialize(directory):
    directory = Path(directory)
    directory.mkdir(exist_ok=True)
    initial = {"format": 1, "revision": 0, "operations": []}
    fd = os.open(directory / "root", os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600)
    try:
        write_all(fd, manifest_bytes(initial))
        os.fsync(fd)
    finally:
        os.close(fd)
    with open(directory / "lock", "ab"):
        pass
    sync_dir(directory)
    # This temporary sandbox's parent directory is outside our recovery image.


# @ref LLP 0001.014#22-durable-publication-errors-and-repository-lifetime —
# Publication authority spans both revision validation and durable root publication.
def publish(directory, op_id, expected_revision, payload, boundary, racy=False):
    directory = Path(directory)
    published = False
    temporaries = []
    digest = hashlib.sha256(payload).hexdigest()
    boundary("start")
    try:
        with open(directory / "lock", "rb") as lock:
            if not racy:
                fcntl.flock(lock, fcntl.LOCK_EX)
            # The recovery reader independently validates untrusted persisted data.
            image = recover(lambda name: (directory / name).read_bytes())
            if not image["valid"]:
                raise OSError("refusing publication over corrupt root: " + image["error"])
            manifest = json.loads((directory / "root").read_bytes())
            del manifest["checksum"]
            for operation in manifest["operations"]:
                if operation["id"] == op_id:
                    if operation["object"] != digest:
                        return {"outcome": "Conflict", "reason": "operation ID reused with different input"}
                    # Retry may have observed an earlier rename whose dir fsync failed.
                    published = True
                    with open(directory / "root", "rb") as root:
                        os.fsync(root.fileno())
                    sync_dir(directory)
                    return {"outcome": "Durable", "revision": manifest["revision"], "retry": True}
            if manifest["revision"] != expected_revision:
                return {"outcome": "Conflict", "revision": manifest["revision"]}
            boundary("checked")
            fd, temporary = tempfile.mkstemp(prefix="object-tmp-", dir=directory)
            temporaries.append(temporary)
            try:
                write_all(fd, payload)
                boundary("object_write")
                os.fsync(fd)
                boundary("object_sync")
            finally:
                os.close(fd)
            object_path = directory / ("object-" + digest)
            try:
                os.link(temporary, object_path)
            except FileExistsError:
                if object_path.read_bytes() != payload:
                    raise OSError("immutable object collision/corruption")
                # An existing name may belong to an interrupted earlier publication.
                with open(object_path, "rb") as existing:
                    os.fsync(existing.fileno())
            boundary("object_link")
            sync_dir(directory)
            boundary("object_dirsync")
            manifest["operations"].append({"id": op_id, "object": digest})
            manifest["revision"] += 1
            fd, temporary = tempfile.mkstemp(prefix="root-tmp-", dir=directory)
            temporaries.append(temporary)
            try:
                write_all(fd, manifest_bytes(manifest))
                boundary("root_temp_write")
                os.fsync(fd)
                boundary("root_temp_sync")
            finally:
                os.close(fd)
            # Mark uncertainty before entering replace: an error at this boundary
            # cannot establish that the namespace was left unchanged.
            published = True
            os.replace(temporary, directory / "root")
            boundary("root_replace")
            sync_dir(directory)
            boundary("root_dirsync")
            boundary("ack")
            return {"outcome": "Durable", "revision": manifest["revision"], "retry": False}
    except (OSError, Interrupted) as error:
        return {"outcome": "OutcomeUnknown" if published else "NotPublished",
                "error": type(error).__name__}
    finally:
        for temporary in temporaries:
            try:
                os.unlink(temporary)
            except FileNotFoundError:
                pass


def recover(read_bytes):
    """Independent consumer: no writer encoding, transition, or lock logic."""
    try:
        raw = read_bytes("root")
        if len(raw) > 65536:
            return {"valid": False, "error": "root too large"}
        manifest = json.loads(raw)
        if set(manifest) != {"format", "revision", "operations", "checksum"} or manifest["format"] != 1:
            return {"valid": False, "error": "schema"}
        body = {key: manifest[key] for key in ("format", "revision", "operations")}
        canonical = json.dumps(body, sort_keys=True, separators=(",", ":")).encode("utf-8")
        if hashlib.sha256(canonical).hexdigest() != manifest["checksum"]:
            return {"valid": False, "error": "manifest checksum mismatch"}
        operations = manifest["operations"]
        if type(manifest["revision"]) is not int or manifest["revision"] != len(operations):
            return {"valid": False, "error": "revision"}
        ids = []
        for operation in operations:
            if set(operation) != {"id", "object"}:
                return {"valid": False, "error": "operation schema"}
            identity, digest = operation["id"], operation["object"]
            if not isinstance(identity, str) or identity in ids:
                return {"valid": False, "error": "duplicate/invalid operation ID"}
            if not isinstance(digest, str) or len(digest) != 64 or any(c not in "0123456789abcdef" for c in digest):
                return {"valid": False, "error": "object identity"}
            content = read_bytes("object-" + digest)
            if hashlib.sha256(content).hexdigest() != digest:
                return {"valid": False, "error": "object hash mismatch"}
            ids.append(identity)
        return {"valid": True, "revision": manifest["revision"], "operation_ids": ids}
    except (OSError, KeyError, ValueError, TypeError, AttributeError) as error:
        return {"valid": False, "error": type(error).__name__}
