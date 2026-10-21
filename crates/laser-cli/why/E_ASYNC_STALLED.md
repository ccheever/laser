Every task is parked and the root has no result.

[observed] Pilot reports this when execution cannot progress without a fake
completion or clock advance. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#11-async-tasks-and-cancellation).

Failing program:

```laser
test "parked forever" {
  let caps = Caps.fake()
  await caps.clock.sleep(10)
}
```

Arrange a runnable task to advance the fake clock or release the scripted
network response before awaiting its dependent task. A host capability must
supply its completion through the host adapter. A stalled run is a trap,
not evidence that the test passed.

Related: `E_DOMAIN_INVALID`, `E_UNSUPPORTED`.
