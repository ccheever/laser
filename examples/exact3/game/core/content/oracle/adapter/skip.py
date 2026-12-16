"""A no-op ABI must change the stock oracle results or abort the replay."""
import os
from pathlib import Path
import subprocess

expected=Path("vectors").read_bytes()
skipped=[]
for entry in ["*", "gc_content_registered", "gc_content_ordinary", "gc_content_setup_word", "gc_content_owned_digest","gc_content_argument_words", "gc_history_apply_next", "gc_authoring_description_check_command_value",
              "gc_content_command_text", "gc_authoring_description_unchecked",
              "gc_content_setup_request", "gc_content_part_unpack","gc_content_part_next",
              "gc_content_provider", "gc_content_scope", "gc_content_read_request", "gc_content_read_complete", "gc_content_hash","gc_content_refusal",
              "gc_content_resource_sort", "gc_content_list_entry", "gc_content_eligible",
              "gc_content_offer", "gc_content_latest", "gc_content_take_due",
              "gc_content_describe_request", "gc_authoring_look_bake",
              "gc_content_command_tool", "gc_content_extent_text"]:
    p=subprocess.run(["./reference"],capture_output=True,timeout=60,
                     env={**os.environ,"GC_CONTENT_SKIP":entry})
    marker=b"skipped "+(b"gc_" if entry=="*" else entry.encode())
    assert marker in p.stderr, (entry,p.stderr[-300:])
    assert p.returncode!=0 or p.stdout!=expected, (entry,"skipped K but vectors matched")
    skipped.append(entry)
Path("skipped").write_text("\n".join(skipped)+"\n")
print("Detected skipped K",skipped)
