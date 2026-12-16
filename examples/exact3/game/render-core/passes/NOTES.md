## For the lead

The passes group will stage shared/contracts/passes.lsrk unchanged in
its sources.order until shared/sources.order includes it. When promoting
the provider, remove that local entry and include the same contract in
oracle/group.py for passes. The plan and post helpers need RcPassHooks,
rc_post_actions, rc_plan_push and rc_plan_new. No schema changes requested.

The aggregate manifest currently fails with
`AssertionError: game/render-core/src/faults.rs`. Values and keys have
already switched to physical lines per the briefs. Please subtract the
terminal empty row in inventory.csv for all 128 files and adjust the
expected total in oracle/join.py to 41,288 when all groups switch. Our
local runner uses the same group order and join, checks the nine physical
line counts against the Rust pin, and writes only passes evidence.
