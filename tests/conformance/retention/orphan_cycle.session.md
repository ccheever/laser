[observed] The paired file is a proposed, unverified session script. Dropping
its last root should leave zero reachable objects and report one
`unreachable_cycles` entry containing an object, captured local and closure.
That census is informational under LLP 0007 P23; it must not fail the session.
Compare `break_cycle.lsr`, which explicitly removes the callback edge and
reports no unreachable cycle. The CLI integration suite separately verifies
that both ordinary run and test execution succeed with this cycle present.
