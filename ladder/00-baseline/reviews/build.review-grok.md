Reachability under-approximates what `main` needs, so native build can drop code Pilot still runs. Output-directory discovery is also wrong for some real paths.

1. `crates/laser-native/src/lower/reachable.rs:18-27` and `:78-90`  
   Only top-level fns and impl fns are indexed, and an impl member is kept only when its own `DefId` is already a callee. A generic call is recorded as the trait method, which is a different def from the impl method that has the body. Trait items are kept only when the trait def itself is reached, and trait method bodies are never indexed, so a reached default method is discarded with the trait. Empty impls are then dropped (`:88`).  
   Concrete input:  
   ```laser
   trait Score { fn score(self) -> i53 ! {trap} }
   value type Wrapper = { n: i53 }
   impl Score for Wrapper {
     fn score(self) -> i53 ! {trap} { self.n }
   }
   fn through<T: Score>(x: T) -> i53 { x.score() }
   fn main(caps: Caps) {
     caps.console.print(through(Wrapper { n: 3 }).to_string())
   }
   ```  
   `through` and `Wrapper` are reached; `Wrapper::score` is not, so the impl is removed. Native build fails or does not print `3`. The same happens for a default body:  
   ```laser
   trait Score { fn score(self) -> i53 ! {trap} { 3 } }
   value type Wrapper = { n: i53 }
   impl Score for Wrapper {}
   fn main(caps: Caps) {
     caps.console.print((Wrapper { n: 0 }).score().to_string())
   }
   ```  
   The new CLI test only calls `w.score()` on a concrete `Wrapper`, so the callee is already the impl method.  
   Fix: index fns nested in traits the same way as impl fns. When a trait method is reached, enqueue the impl method that satisfies it for each concrete type used at a reached call (receiver or type argument). Keep a trait item if any nested method def was reached. Walk those bodies before filtering. Leave uncalled inherent methods out so `test_only` on a reached type stays excluded.

2. `crates/laser-native/src/lower/reachable.rs:63-75` and `:106-122`, with `crates/laser-sema/src/check/mod.rs:314`  
   The published call graph stores only callee def ids. The AST walk reads `tables.ty` (the expression result) and `Res::Def`, and only for `FnBody::Block`. A type that appears only as a call type argument never becomes a root, so its item is deleted while the call that names it stays in `main`.  
   Concrete input:  
   ```laser
   value type Leaf = { n: i53 }
   fn hole<T>(x: i53) -> i53 { x }
   fn main(caps: Caps) { caps.console.print(hole::<Leaf>(3).to_string()) }
   ```  
   `hole`'s signature is `i53`; the call's result type is `i53`. `Leaf` is stripped. Lowering still has `hole::<Leaf>` and then fails looking up `Leaf`, or the system compiler fails on the generated reference. The same walk never sees a non-block fn body or a const/assoc-const initializer, so a `Leaf { ... }` that occurs only there is dropped the same way.  
   Fix: when publishing edges, keep type arguments, or while walking a call read its type arguments and substitutions and pass them through `types`. Scan every fn-body variant that contains expressions, and scan initializers of reached non-fn items. Add a CLI case for `hole::<Leaf>`.

3. `crates/laser-native/src/lower/reachable.rs:86`  
   `ImplItem::AssocType` is always removed, including when a sibling method on that impl was reached. The impl is then dropped entirely if that was its only member (`:88`).  
   Concrete input:  
   ```laser
   trait Carrier { type Item; fn get(self) -> i53 ! {trap} }
   value type Wrapper = { n: i53 }
   impl Carrier for Wrapper {
     type Item = i53
     fn get(self) -> i53 ! {trap} { self.n }
   }
   fn main(caps: Caps) {
     caps.console.print(Wrapper { n: 3 }.get().to_string())
   }
   ```  
   `get` is kept and `type Item = i53` is removed, so the impl is incomplete. Native lowering fails, or it emits an impl the system compiler rejects. If associated types are outside the native subset, this reached impl should be `E_UNSUPPORTED` for `Carrier::Item`.  
   Fix: keep an assoc type whose def was reached, or whose parent impl method was reached. Diagnose it as unsupported when the emitter cannot lower it.

4. `crates/laser-cli/src/native.rs:101-104` and `:205`  
   A directory argument is used as the output root with no parent walk. A file argument walks parents, but any `package.json` whose text contains the substring `"laser"` is treated as the package. `"name": "laser-runtime"` matches.  
   Concrete inputs:  
   - `proj/package.json` is `{"laser":{}}`, `proj/src/main.lsr` is `fn main(caps: Caps) {}`, and the command is `laser build proj/src --target native`. The binary is written to `proj/src/target/native/main-c`.  
   - `proj/vendor/laser-runtime/package.json` is `{"name":"laser-runtime"}`, `proj/package.json` is `{"laser":{}}`, and the command is `laser build proj/vendor/laser-runtime/examples/main.lsr --target native`. The walk stops at `proj/vendor/laser-runtime/target/native`.  
   The new test only passes `src/main.lsr` under a package.json that is exactly `{"laser":{}}`.  
   Fix: run the same package-root walk for directories and files, and treat a directory as a Laser package only when parsed JSON has a `laser` key. Prefer the package root `load` already resolved.
