1. **[P2] [comments.rs:103](/Users/ccheever/projects/laser-lane-fmt/crates/laser-syntax/src/printer/comments.rs:103) — Assigning IDs can exhaust memory.**  
   `align` retains every Myers frontier, requiring quadratic memory in the edit distance. This concrete input generates 70,000 inserted attribute tokens during first-time formatting:

   ```python
   source = "// keep\n" + "".join(
       f"fn f{i}() {{}}\n" for i in range(10_000)
   )
   ```

   The retained trace alone requires over 19 GB, potentially aborting formatting on a small source file. **Fix:** align within individual items using recorded output positions, or otherwise bound alignment memory and work.

2. **[P2] [comments.rs:400](/Users/ccheever/projects/laser-lane-fmt/crates/laser-syntax/src/printer/comments.rs:400) — Hoisted comments break idempotence.**

   ```laser
   value type Pair = { n: i53 }
   fn f() {
     let p = Pair {
       n: 1,
       // keep
     }
   }
   ```

   The comment is hoisted before `let`, but `after` still points to the record’s closing brace. This condition consequently adds two extra indentation spaces: the first format gives the comment four spaces; the second gives it two. An immediate `fmt --check` fails. **Fix:** add closing-block indentation only when the insertion remains immediately before that closing brace, rather than after hoisting.

3. **[P2] [comments.rs:308](/Users/ccheever/projects/laser-lane-fmt/crates/laser-syntax/src/printer/comments.rs:308) — Parameter-attribute comments merge at the function’s end.**

   ```laser
   fn f(
     #[noescape] // first
     a: fn(),
     #[noescape] // second
     b: fn()
   ) {}
   ```

   Both closed attributes occupy the same canonical line, so both comments are appended at its end, producing `{} // first // second`. They lose their parameter associations and become one lexical comment, violating the trailing-comment rule. **Fix:** wrap after a parameter attribute carrying trailing trivia and retain its comment there; reserve the current line-end behavior for standalone item attributes.

4. **[P2] [comments.rs:361](/Users/ccheever/projects/laser-lane-fmt/crates/laser-syntax/src/printer/comments.rs:361) — Projection-ending comments escape their declaration.**

   ```laser
   value type P = { n: i53 }
   value type Q = P.{
     n
     // selection end
   }
   ```

   The projection prints on one line, and `grouped_gap` excludes braces. Consequently, the fallback hoists the comment before `Q`, instead of retaining it at the selection’s end. Projections are declarations, so the expression-hoisting exception does not apply. **Fix:** recognize projection and patch selection boundaries and expand their brace lists when comments require it.