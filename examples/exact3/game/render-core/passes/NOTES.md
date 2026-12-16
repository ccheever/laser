## For the lead

The passes group will stage shared/contracts/passes.lsrk unchanged in
its sources.order until shared/sources.order includes it. When promoting
the provider, remove that local entry and include the same contract in
oracle/group.py for passes. The plan and post helpers need RcPassHooks,
rc_post_actions, rc_plan_push and rc_plan_new. No schema changes requested.
