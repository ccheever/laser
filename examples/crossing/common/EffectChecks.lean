-- @ref LLP 0049.017.014#replaying-effects
import Journal
namespace EffectChecks
open Route Journal

-- STP/LDP X, two trips through BL and a backwards CBNZ, then
-- LDUR W from the output cell. Return in x17 independently of BL.
def loop : Job :=
  ⟨[(0,0xa9000460),(4,0xa9402468),(8,0x94000005),(12,0xf1000484),
    (16,0xb5ffffc4),(20,0xb85fc06a),(24,0xd65f0220)],[],10,0⟩

def start : State := {r := fun
  | 0 => 0x1234567887654321 | 1 => 0xdeadbeef00000007 | 3 => 104
  | 4 => 2 | 17 => 400 | _ => 0}

-- Consume the high half of the previous wide store and the result
-- of the previous call. Overwrite a location twice within one call.
def increment : Call := fun dest s m => do
  guard (dest == 28 && s.r 30 == 12 && m 108 == 0x12345678)
  return (s,[⟨100,99,false⟩,⟨100,m 100+1,false⟩])

def initial : Memory := fun _ => 8

def summary {σ} (y : Answer σ) :=
  (y.stop,y.state.r 8,y.state.r 9,y.state.r 10)

example : (run loop increment start initial).map summary =
    some (.back 400,0x1234567887654321,0xdeadbeef00000007,10) := by rfl
example : (trace loop increment start initial).map summary =
    some (.back 400,0x1234567887654321,0xdeadbeef00000007,10) := by rfl
example : (trace loop increment start initial).map (fun y => y.data.flatMap Event.cells) =
    some [100,100,100,100,112,116,104,108] := by rfl
example : (run loop increment start initial).map (fun y => (y.data 100,y.data 116,y.data 120)) =
    some (10,0xdeadbeef,8) := by rfl

-- The second call refuses after seeing the first edit. No successful
-- answer is available, even though the model processed a prefix.
def once : Call := fun d s m => if m 100 == 8 then increment d s m else none
example : trace loop once start initial = none := by rfl
example : run loop once start initial = none := by rw [project];rfl
example : run {loop with fuel := 9} increment start initial = none := by rw [project];rfl
example : run {loop with code := loop.code.set 1 (4,0)} increment start initial = none := by rfl

-- Operand classes and immediate boundaries of the added projections.
example : extended 0 0xb90053ff = some (.storeOffset 31 31 80) := by rfl
example : extended 0 0xb81003a0 = some (.storeOffset 0 29 (2^64-256)) := by rfl
example : extended 0 0xb80ff3a0 = some (.storeOffset 0 29 255) := by rfl
example : extended 0 0xb81007a0 = none := by rfl
example : extended 4 0xb7ffffe0 = some (.branchBit 0 63 true 0) := by rfl
example : extended 0 0x3600005f = none := by rfl
example : extended 0 0x4f02e787 = some (.imm 39 0x5c5c5c5c5c5c5c5c) := by rfl
example : extended 0 0x4f02f787 = none := by rfl
example : extended 0 0xb93fffff = some (.storeOffset 31 31 16380) := by rfl
example : extended 32768 0x36040000 = some (.branchBit 0 0 false 0) := by rfl
example : extended 32768 0x3703ffe0 = some (.branchBit 0 0 true 65532) := by rfl

def bitExit (op : Nat) (v : Word) :=
  (run ⟨[(0,op)],[4,8],2,0⟩ increment {r := fun _ => v} initial).map Answer.stop

example : bitExit 0x36f80040 0x80000000 = some (.exit 4) := by rfl
example : bitExit 0xb6000040 0x80000000 = some (.exit 8) := by rfl
example : bitExit 0xb6000040 0x100000000 = some (.exit 4) := by rfl
example : bitExit 0xb6f80040 0x100000000 = some (.exit 8) := by rfl
example : bitExit 0xb6f80040 0x8000000000000000 = some (.exit 4) := by rfl

-- STUR WZR uses zero as data even with a nonzero SP.
example : (run ⟨[(0,0xb81903bf)],[4],2,0⟩ increment {r := fun _ => 224} initial).map
    (fun y => y.data 112) = some 0 := by rfl
example : (run ⟨[(0,0xb90053ff)],[4],2,0⟩ increment {r := fun _ => 224} initial).map
    (fun y => (y.data 304,y.data 224)) = some (0,8) := by rfl

-- The second half of a wide store would escape. The narrow store fits.
example : Within ⟨64,16⟩ [.write ⟨76,99,false⟩] := by
  simp only [Within,List.mem_singleton,forall_eq,Event.within]
  unfold Region.fits
  decide +kernel
example : ¬Within ⟨64,16⟩ [.write ⟨76,99,true⟩] := by
  intro h
  have bad := h _ (List.mem_singleton_self _)
  exact (by unfold Region.fits; decide +kernel : ¬(Region.mk 64 16).fits 76 true) bad
example : extended 0 0x0f00e400 = none := by rfl
example : extended 0 0x4f00c400 = none := by rfl

-- Alignment and extent do not imply uniqueness. The second aligned
-- store overwrites the high half of the first.
def aliased : History := [.write ⟨68,9,true⟩,.write ⟨64,0x1234567800000007,true⟩]
example : Within ⟨64,16⟩ aliased := by
  simp only [Within,aliased,List.mem_cons,List.not_mem_nil,or_false]
  intro e h
  rcases h with rfl|rfl <;> simp only [Event.within,Region.fits] <;> decide +kernel
example : pair (replay initial aliased) 64 = 0x900000007 := by rfl
end EffectChecks
