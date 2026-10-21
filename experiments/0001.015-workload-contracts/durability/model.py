"""Finite persistence model, independent from the POSIX adapter's syscall code.

A crash selects bytes for dirty inodes and old/new values for dirty names. File
sync fixes bytes; directory sync fixes names. Root rename has atomic visibility.
These are assumptions, not inferred properties of the machine running this file.
"""
import hashlib
import itertools
import json

from store import recover


MODEL = "ordered-file-and-directory-sync-v1"
PAYLOAD = b"new immutable payload\n" * 3
OLD_PAYLOAD = b"previous reachable payload\n"


def root_bytes(operations):
    # Intentionally a separate encoder; recovery consumes only the specified format.
    body = {"operations": operations, "format": 1, "revision": len(operations)}
    canonical = json.dumps(body, separators=(",", ":"), sort_keys=True).encode("ascii")
    body["checksum"] = hashlib.sha256(canonical).hexdigest()
    return json.dumps(body, indent=1).encode("ascii")


class StorageImage:
    def __init__(self):
        old_digest = hashlib.sha256(OLD_PAYLOAD).hexdigest()
        self.old_operations = [{"id": "base", "object": old_digest}]
        self.bytes_now = {"old-root": root_bytes(self.old_operations), "old-data": OLD_PAYLOAD}
        self.bytes_synced = dict(self.bytes_now)
        self.names_now = {"root": "old-root", "object-" + old_digest: "old-data"}
        self.names_synced = dict(self.names_now)

    def write(self, inode, content):
        self.bytes_now[inode] = content
        self.bytes_synced.setdefault(inode, b"")

    def file_sync(self, inode):
        self.bytes_synced[inode] = self.bytes_now[inode]

    def link(self, name, inode):
        self.names_now[name] = inode

    def directory_sync(self):
        self.names_synced = dict(self.names_now)

    def crash_images(self):
        dirty_files = sorted(k for k in self.bytes_now if self.bytes_now[k] != self.bytes_synced[k])
        file_options = []
        for inode in dirty_files:
            full = self.bytes_now[inode]
            file_options.append(list(dict.fromkeys([self.bytes_synced[inode], full, full[:len(full) // 2]])))
        dirty_names = sorted(k for k in self.names_now
                             if self.names_now[k] != self.names_synced.get(k))
        name_options = [[self.names_synced.get(k), self.names_now[k]] for k in dirty_names]
        for byte_choices in itertools.product(*file_options):
            for name_choices in itertools.product(*name_options):
                contents = dict(self.bytes_synced)
                contents.update(zip(dirty_files, byte_choices))
                names = dict(self.names_synced)
                names.update(zip(dirty_names, name_choices))
                files = {name: contents[inode] for name, inode in names.items() if inode is not None}
                choices = {"inode_bytes": {k: len(v) for k, v in zip(dirty_files, byte_choices)},
                           "directory_entries": dict(zip(dirty_names, name_choices))}
                yield files, choices


def inspect_image(files, acknowledged, reported, variant, boundary, choices):
    recovery = recover(files.__getitem__)
    violations = []
    if not recovery["valid"]:
        violations.append("published root lacks validated closure")
    else:
        ids = recovery["operation_ids"]
        if "base" not in ids:
            violations.append("previous operation lost")
        if acknowledged and "next" not in ids:
            violations.append("acknowledged durable operation lost")
        if reported == "NotPublished" and "next" in ids:
            violations.append("false rollback/non-publication report")
    if violations:
        return {"variant": variant, "boundary": boundary, "acknowledged": acknowledged,
                "reported": reported, "crash_choices": choices, "recovery": recovery,
                "violations": violations}
    return None


def run_variant(variant):
    storage = StorageImage()
    digest = hashlib.sha256(PAYLOAD).hexdigest()
    acknowledged = False
    replaced = False
    observations = []
    counterexamples = []
    # This transition table describes the protocol; it does not call publish(),
    # emulate Python exceptions, or assert that cache survival equals durability.
    actions = [
        ("object_write", lambda: storage.write("new-data", PAYLOAD)),
        ("object_sync", lambda: storage.file_sync("new-data") if variant != "missing_object_flush" else None),
        ("object_link", lambda: storage.link("object-" + digest, "new-data")),
        ("object_dirsync", storage.directory_sync),
        ("root_temp_write", lambda: storage.write("new-root", root_bytes(storage.old_operations + [{"id": "next", "object": digest}]))),
        ("root_temp_sync", lambda: storage.file_sync("new-root")),
        ("root_replace", lambda: storage.link("root", "new-root")),
        ("root_dirsync", storage.directory_sync),
        ("ack", lambda: None),
    ]
    for boundary, action in actions:
        action()
        if boundary == "root_replace":
            replaced = True
            if variant == "early_ack":
                acknowledged = True
        if boundary == "ack":
            acknowledged = True
        reported = "Durable" if acknowledged else ("OutcomeUnknown" if replaced else "NotPublished")
        if variant == "false_rollback" and replaced and not acknowledged:
            reported = "NotPublished"
        image_count = 0
        failures = 0
        for files, choices in storage.crash_images():
            image_count += 1
            failure = inspect_image(files, acknowledged, reported, variant, boundary, choices)
            if failure:
                failures += 1
                # Keep one compact witness per boundary; counts retain the full run.
                if not any(c["boundary"] == boundary for c in counterexamples):
                    counterexamples.append(failure)
        observations.append({"boundary": boundary, "reported": reported,
                             "crash_images": image_count, "failing_images": failures})
    return {"variant": variant, "observations": observations,
            "images": sum(o["crash_images"] for o in observations),
            "failing_images": sum(o["failing_images"] for o in observations),
            "counterexamples": counterexamples}


def run_models():
    return {"model": MODEL,
            "assumptions": [
                "single host; cooperating writers hold publication authority",
                "successful file sync fixes that inode's written bytes",
                "successful directory sync fixes completed entries in that directory",
                "root replacement has atomic old/new namespace recovery",
                "dirty new inode data may be empty, complete, or first half only",
                "dirty directory entries may independently retain old or new values",
                "no out-of-model corruption, hardware lies, reclamation, or distributed state",
            ],
            "variants": [run_variant(v) for v in (
                "candidate", "missing_object_flush", "early_ack", "false_rollback") ]}
