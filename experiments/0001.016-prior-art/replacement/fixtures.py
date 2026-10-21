"""Frozen input construction; no candidate or oracle implementation lives here."""
import copy
import hashlib
import json


def encoded(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":")).encode()


def corpus():
    sequences = []
    for sequence in range(30):
        modules = {}
        for index in range(8):
            modules["m%d" % index] = {
                "interface": {"input": "i32", "output": "i32", "effects": []},
                "layout": ["count", "salt"], "schema": 1,
                "bodies": {"main": "x * %d + state.count * 3 + state.salt * 7 + %d" %
                           (index + 2, sequence),
                           "alternate": "x * %d + state.count * 3 + state.salt * 7 + %d" %
                           (index + 3, sequence + 101)},
                "dispatch": "main", "initial": {"count": 5 + index, "salt": 17 - index},
                "retained": {"schema": 1, "layout": ["count", "salt"], "slots": [5 + index, 17 - index]},
                "tests": {"inputs": [-2, 0, 9],
                          "expected": [x * (index + 2) + (5 + index) * 3 + (17 - index) * 7 + sequence
                                       for x in [-2, 0, 9]]}}
        target = "m%d" % (sequence % 8)
        revisions = []

        def freeze(label):
            revisions.append({"label": label, "modules": copy.deepcopy(modules)})

        freeze("baseline")
        modules[target]["bodies"]["main"] += " + %d" % (11 + sequence)
        freeze("body")
        if sequence % 2:
            modules[target]["interface"]["input"] = "text"
        else:
            modules[target]["interface"]["effects"] = ["io"]
        freeze("interface-refusal")
        modules[target]["interface"] = {"input": "i32", "output": "i32", "effects": []}
        modules[target]["layout"] = ["salt", "count"]
        freeze("layout-reorder-and-interface-restore")
        modules[target]["dispatch"] = "alternate"
        freeze("dispatch")
        modules[target]["tests"]["expected"][0] += 777
        modules[target]["tests"]["inputs"].append(4 + sequence)
        modules[target]["tests"]["expected"].append(-5000)
        freeze("test-input-and-expectation")
        modules[target]["retained"] = {"schema": 1, "layout": ["salt", "count"],
                                        "slots": [17 - sequence % 8, 5 + sequence % 8]}
        freeze("retained-state-compatible")
        sequences.append({"sequence": sequence, "edited_module": target, "revisions": revisions})
    return sequences


def identity(sequences):
    return hashlib.sha256(encoded(sequences)).hexdigest()
