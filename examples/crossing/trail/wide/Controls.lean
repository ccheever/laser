-- @ref LLP 0049.017.011#carrying-state-through-blocks
import ElmFeed
import FirFeed
import Alternatives
namespace Difference
open ArmBlock Laser.Portable Elm.Trail
set_option maxRecDepth 16384
set_option maxHeartbeats 5000000

def view (pc : Nat) (xs : List Nat) : Env :=
  ⟨pc,fun q => if 4096 ≤ q ∧ q%4 = 0 then xs[(q-4096)/4]? else none,12288⟩
def regs (n : Nat) : State :=
  ⟨fun i => [4096,n,8192,8,0,12288][i]?.getD 777,fun _ => ⟨1,2,3,4⟩,⟨true,false⟩,none⟩

abbrev difference (body : LinkedEntry) (changed : Words) (xs : List Nat)
    (x y : Nat) (w v : Writes) :=
  let e := view body.origin xs
  let s := regs xs.length
  let test := Wide.checkWith (fun _ => true)
  run e.read 160 (initial s.r body.source.params 0) body.source.body =
    prependWrites w (.value x) ∧
  test body.words x w e 0 s [] = true ∧ test changed x w e 0 s [] = false ∧
  test changed y v e 0 s [] = true

-- Two cancelling pairs overwrite one cell. Missing the first write
-- preserves every final value, including the cell beyond the live prefix.
abbrev losesEdit (body : LinkedEntry) (alt : Words) :=
  difference body alt [7,7,9,9] (pack 4 0) (pack 4 0) [(8192,7),(8192,9)] [(8192,9)]

theorem history : losesEdit writer skipped ∧
    ∀ (m : Memory) p, applyWrites m [(8192,7),(8192,9)] p = applyWrites m [(8192,9)] p := by
  refine ⟨by decide +kernel,?_⟩
  intro m p
  by_cases same : p = 8192 <;> simp [applyWrites,update,same]

theorem historyAgain : losesEdit Fir.Trail.writer skippedAgain := by decide +kernel

-- Caching the third word after four appends misses a pop on the next
-- group. Check the wrong count and the entire wrong history as well.
abbrev missesPop (body : LinkedEntry) (alt : Words) :=
  let start := [(8192,1),(8196,2),(8200,3),(8204,4)]
  difference body alt [1,2,3,4,4,5,6,7] (pack 8 6) (pack 8 8)
    (start++[(8204,5),(8208,6),(8212,7)])
    (start++[(8208,4),(8212,5),(8216,6),(8220,7)])

theorem cache : missesPop writer stale := by decide +kernel
theorem cacheAgain : missesPop Fir.Trail.writer staleAgain := by decide +kernel

-- The third word pops the old top and the fourth puts it back.
-- The packet and live cells agree, but slot four must still hold 7.
abbrev missesOverlap (body : LinkedEntry) (alt : Words) :=
  let start := [(8192,1),(8196,2),(8200,3),(8204,4),(8208,7)]
  difference body alt [1,2,3,4,7,7,4,4] (pack 8 4) (pack 8 4)
    (start++[(8204,4)]) (start++[(8208,4)])

theorem overlap : missesOverlap writer unchecked := by decide +kernel
theorem overlapAgain : missesOverlap Fir.Trail.writer uncheckedAgain := by decide +kernel

#print axioms overlap
#print axioms overlapAgain
#print axioms history
#print axioms historyAgain
#print axioms cache
#print axioms cacheAgain
end Difference
