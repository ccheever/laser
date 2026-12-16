# Window integration

## For the lead

Keep the window join list in the release. It imports the shared app
slot, hook, diagnostic, paragraph, environment guard and wake APIs.
The standalone build joins text, navigation, session and window in
manifest order. When combining groups install the text adapter once,
run shared/oracle/app_provider.py once on a fresh workspace, export
AH_ADAPTER as its parent directory and install the shared diagnostic
rewrite after window. The window provider builds the Plan diagnostic
archive there. Parent integration still supplies its own Plan decoder.

The 914 lines of window.rs remain partial. The current interfaces cover
the boot requests, callback decisions, measurement continuations and
diagnostic contents. The following state still crosses ownership domains.

* The engine app directory retains Arc<WindowWaker> with an atomic
  closed flag. ah_waker_use chooses invoke or release for one live
  attachment. It has no registered callback identity or last-use
  protocol. Please expose a generation-checked wake handle in the
  registry with retain for an in-flight broadcast, close on unregister,
  invocation after unlocking and exactly one final release after the
  last borrower. The JNI owner must keep the VM and global reference
  alive through that release. The caller may supply an ordinary Rust
  closure with no VM. It must never enter the JNI guard.
* ah_measure_start and ah_measure_continue own each six-word call.
  The engine takes a boxed StyledPlatform and retains the concrete
  measurer and cache storage. A session-owned provider ID, storage
  lease and final release on boot failure or engine destruction are
  needed to replace that box. Nested measurements must remain legal.
* The hook API selects the shaper and the kept input correctly.
  A device run still needs the JNI owner's live install_jni endpoint.
  The session owner retains the concrete CoreEngine and carrier.

The host wake test lends the callback through the real boot and
registry and uses a recording VM. A device must verify attachment,
exception clearing and disposal with actual references. The two
history APKs need Activity foreground and accessibility observations.
There is no dependent package to run for rung 3.

Bit one of resize input word nine selects the Arm zero tie rule.
Bit zero selects safe placement.
