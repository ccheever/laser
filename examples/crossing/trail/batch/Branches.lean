-- @ref LLP 0049.017.011#moving-blocks-between-proved-boundaries
import Boundaries

namespace Difference
open ArmBlock Fragment
set_option maxRecDepth 16384
set_option maxHeartbeats 12000000

abbrev i := ElmLoop.Trail.Feed.firstPC
abbrev j := FirLoop.Trail.Feed.firstPC
abbrev k := ElmLoop.Trail.Feed.publishPC
abbrev q := FirLoop.Trail.Feed.publishPC

-- Try transferring the induction proof itself, before checking fits.
theorem edits :
    (changedRefill.all fun ws => !route left (slice ws j q) i j k q) = true := by
  decide +kernel

theorem incomplete :
    route left right i j k q 0 = false ∧
    route left right i j k q 1024 0 = false ∧
    route left right i j k (q+1) = false ∧
    route left (right ++ [0xd65f03c0]) i j k q = false := by
  decide +kernel

-- The temporary marker deliberately hides the publication word.
-- The real exit obligation in redirect is essential.
theorem premature :
    let early := endAt right q
    route left early i j k q = true ∧ ¬ Path.Exit.checked early [q] (.cut q) := by
  have valid : q < right.length := by decide +kernel
  refine ⟨by decide +kernel, ?_⟩
  rintro ⟨_,op,h,ne⟩
  rw [marked valid] at h
  cases h
  exact ne rfl

-- A NOP survives even Exit.checked. Publication still needs the
-- exact linked output instruction. No state can witness Wide.End.
theorem noPublish :
    let nop := right.set q 0xd503201f
    let linked := Fir.Trail.writer.words.set q 0xd503201f
    route left nop i j k q = true ∧ Path.Exit.checked nop [q] (.cut q) ∧
    fits right linked = false ∧
    ∀ e s x post, ¬ Wide.End linked e q s x post := by
  refine ⟨by decide +kernel, ⟨.head _,.act .nop,by decide +kernel,by simp⟩,
    by decide +kernel, ?_⟩
  intro e s x post h
  obtain ⟨_,d,a,off,_,_,f,_⟩ := h
  have bad : fetch (Fir.Trail.writer.words.set q 0xd503201f) q = some (.act .nop) := by
    decide +kernel
  rw [bad] at f
  cases f

#print axioms noPublish
#print axioms edits
#print axioms incomplete
#print axioms premature
end Difference
