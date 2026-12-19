-- @ref LLP 0049.017.011#reusing-a-loop-before-linking
import Facts
import WriterLoop
namespace Trail.Feed
open ArmBlock ArmBlock.Path Laser.Portable
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

-- Reuse even the portable entry and rejection proofs. Insist on
-- exactly their source, including the continuation past the loop.
theorem matchesLoop : WriterLoop.Trail.matchesBody writer.source writer.words :=
  ⟨rfl,by decide +kernel⟩

export WriterLoop.Trail.Feed
  (Views Areas args regs accessible enter invalid budget Mark process final)

-- Linked positions and entry proof.

-- The result type forces agreement on the entry, cut and live state.
-- The linked proof must still justify the loan, publish the result
-- and check the calling convention.
theorem runWriter {a : Views} {e : Env} {s : State}
    (bound : Areas a) {x : Mark} (start : (process a).live x e s)
    (zero : x.i = 0 := by rfl) :
    Reaches writer.words [publishPC] e firstPC s (final a e x) :=
  Fragment.install matchesLoop.2 (WriterLoop.Trail.Feed.runWriter
    (a:=a) (x:=x) (e:=e) (s:=s) bound start zero)

#print axioms matchesLoop
#print axioms runWriter
end Trail.Feed
