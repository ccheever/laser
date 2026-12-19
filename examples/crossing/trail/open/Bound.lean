-- @ref LLP 0049.017.011#checking-the-consumer-once
import ElmAccept
import FirAccept
import Sample
namespace Trial
open Sequence Laser.Portable
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000

-- Check the pairs of ranges not covered by either local inspection.
def apart (a i n b j m : Nat) : Bool :=
  (a+n ≤ b || b+m ≤ a) && (i+n ≤ j || j+m ≤ i)

def same : Bool :=
  let a := Elm.Laser.Portable.caller
  let b := Fir.Laser.Portable.caller
  let w := Elm.Trail.writer
  let v := Fir.Trail.writer
  Elm.Laser.Portable.imageBlake3 == Fir.Laser.Portable.imageBlake3 &&
  Elm.Laser.Portable.imageBlake3.length == 64 &&
  a.symbol != b.symbol && w.symbol != v.symbol && w.words != v.words &&
  apart a.origin a.offset a.bytes b.origin b.offset b.bytes &&
  apart a.origin a.offset a.bytes v.origin v.offset v.bytes &&
  apart w.origin w.offset w.bytes b.origin b.offset b.bytes &&
  apart w.origin w.offset w.bytes v.origin v.offset v.bytes

theorem bound :
    same = true ∧ Elm.Trail.reader = Fir.Trail.reader ∧
    History empty 3 0 [Elm.provider,Fir.provider,Elm.provider,Fir.provider,Fir.provider] visits :=
  ⟨by decide +kernel,rfl,mixed Elm.provider Fir.provider⟩

-- The cached writer's valid proof cannot justify the original
-- implementation demand or vice versa. Both exported symbols exist.
theorem stale :
    Fir.Laser.Portable.caller.checked Elm.Laser.Portable.linkedEntries = false ∧
    Elm.Laser.Portable.caller.checked Fir.Laser.Portable.linkedEntries = false ∧
    Elm.Trail.writer.words ≠ Fir.Trail.writer.words := by decide +kernel

-- Only providers from this image can be chosen by this schedule.
theorem anySchedule {m cap n} (capacity : cap ≤ 1024) (own : owns m cap n)
    (route : List Bool) (inputs : List (List Nat)) (len : route.length = inputs.length)
    (bounded : ∀ xs ∈ inputs, xs.length ≤ 1024) :
    same = true ∧ Elm.Trail.reader = Fir.Trail.reader ∧
    ∃ bs, bs.map Batch.input = inputs ∧ accepted m cap n bs = true ∧
      History m cap n (route.map fun b => if b then Fir.provider else Elm.provider) bs :=
  ⟨bound.1,bound.2.1,produce capacity own _ inputs (by simpa using len) bounded⟩

theorem invalidCounts : refuses Elm.provider ∧ refuses Fir.provider :=
  ⟨invalid _,invalid _⟩

#print axioms invalidCounts
#print axioms anySchedule
#print axioms bound
#print axioms stale
end Trial
