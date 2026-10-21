A child-instance message or callback would carry state across its isolation boundary.

Requests and responses must be handle-free frozen data. Objects, views, resources, capabilities, and functions cannot be message payloads. Spawn callbacks must be function items; a closure is not an isolated entry point.

See [LLP 0001.019](../../../llp/0001.019-six-composition-improvements.rfc.md#5-failure-isolation-a-child-instance-as-a-library-construct).

Failing program:

```laser
object type Request = { n: i53 }
fn init(caps: Caps) -> i53 { 0 }
fn handle(inout state: i53, request: Frozen<Request>) -> Frozen<i53> ! {alloc} {
  Frozen.new(state)
}
fn spawn(own caps: Caps) ! {alloc, io} {
  match Instance.spawn<i53, Request, i53>(init, handle, caps) {
    Ok(worker) => worker.close(),
    Err(_) => (),
  }
}
```

Fixed program:

```laser
frozen type Request = { n: i53 }
fn init(caps: Caps) -> i53 { 0 }
fn handle(inout state: i53, request: Frozen<Request>) -> Frozen<i53> ! {alloc} {
  Frozen.new(state)
}
fn spawn(own caps: Caps) ! {alloc, io} {
  match Instance.spawn<i53, Request, i53>(init, handle, caps) {
    Ok(worker) => worker.close(),
    Err(_) => (),
  }
}
```

Related: `E_OBJECT_IN_FROZEN`, `E_DOMAIN_INVALID`.
