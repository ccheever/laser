"""Verify published worker sweeps without duplicating the writer's local cache."""
from pathlib import Path
import json
import os


def published(name, args, cache_key):
    data = json.loads(Path("evidence.json").read_text())
    saved = data["mutations"][name]
    cmd = " ".join(args) + " --out $W/" + name + ".tsv"
    # campaign.key hashes the actual staged replay, K, providers, command
    # and compiler pin. The worker lane publishes its key and verdicts.
    if (saved["compiler"] != os.environ["K_PIN"] or saved["cache_key"] != cache_key
            or saved["seeded"] != 40 or saved["refused"] != 40 or saved["equivalent"]
            or dict(command=cmd, exit=0) not in data["commands"]):
        raise ValueError(f"workers/{name} needs a new worker campaign")
    print("verified published worker campaign", name, cache_key, flush=True)
    return saved


def stage(checker):
    """Connect the scratch copy's existing cache lookup to committed evidence."""
    text = checker.read_text()
    if 'saved=None if name.startswith("compiler")' not in text:
        raise ValueError("worker mutation harness changed, review the cache adapter")
    text = text.replace('name in ("handoff","warm_queue") else previous(',
                        'name in ("handoff","warm_queue","warm","pipelines") else previous(')
    key = "        cached=campaign.key(name,S,args)\n"
    if text.count(key) != 1:
        raise ValueError("unknown worker cache recipe")
    begin = text.index(key) + len(key)
    end = text.index("    return counts", begin)
    text = text[:begin] + '''        import worker_proofs
        counts[name]=worker_proofs.published(name,args,cached.stem)
''' + text[end:]
    checker.write_text(text)
