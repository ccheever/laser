# Frames

Use the ordered join. The shared vocabulary includes nested records
and tags that exceed the current native plain field import format.

## For the lead

No changes to frozen types requested.

The immutable u64 token specialization now calls Reads and Looks.
Use gc_frames_new and gc_looks_default with fresh zeroed session loans.
Keep the key bytes stable across retained rows and change logs. Supply
one alternate bank for turns and dependencies. Read s.bank only after
gc_frames_publish succeeds. Retire claims before another attempt.
