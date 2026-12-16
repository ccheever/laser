# Vulkan corpus integration

The corpus directory remains a test driver with an empty join.txt. It
uses commands and queue from their join manifests and the published device
validation files. The lead still owns the stock dependent overlay.

## For the lead

No shared record changes. Please notify corpus when gv_queue_submit and
gv_queue_poll can accept whole frames and return ordered replies with
readback bytes and counters. The current snapshot exposes prefix decisions
only. The host also needs SPIRV-Tools v2025.1, the validation layer and a
supported device for both executors. Keep corpus out of production joins.

The default corpus runner leaves the checkout untouched. For a fresh
host-specific result in combined.py, read
`$CARGO_TARGET_DIR/vulkan_corpus/evidence.json` after the group succeeds.
The file inside the staged checkout is the last committed snapshot.
