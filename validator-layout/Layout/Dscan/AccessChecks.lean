import Layout.Dscan.TraceSound

/-! [observed] The old access checker implies the exact AccessAt demands on
one admitted empty-input trace. No general checker soundness is asserted.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — test the real guard interface, not just its Boolean approximation.
-/
namespace Layout.Dscan.AccessChecks
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse TraceChecks EntryChecks TraceSound
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

instance windowDecision (a : Addr) (n : Nat) (b : Addr) : Decidable (Window a n b) := by
  unfold Window
  infer_instance
instance keptDecision (a : Addr) : Decidable (KeptByte entry.a a) := by
  unfold KeptByte FixedByte
  infer_instance
instance policyKeepDecision (a : Addr) : Decidable (pairing.policy.keep a) := keptDecision a
instance outsideDecision (a : Addr) (n : Nat) : Decidable (pairing.policy.StoreOutside a n) := by
  unfold MemoryPolicy.StoreOutside
  -- [observed] The generic BitVec forall instance enumerates 2^64 addresses.
  -- Force the finite slot list, which is the actual quantifier's domain.
  letI : Decidable (∀ slot ∈ pairing.policy.slots, ∀ k, k < 8 →
      ¬ Window a n (slot+BitVec.ofNat 64 k)) := List.decidableBAll _ _
  infer_instance
instance poolDecision (a : Addr) (n : Nat) : Decidable (∃ offset : Nat,
    a = pairing.policy.oldPool+BitVec.ofNat 64 offset ∧ offset+n ≤ pairing.policy.poolBytes) := by
  apply decidable_of_iff (∃ offset ∈ List.range 310,
    a = pairing.policy.oldPool+BitVec.ofNat 64 offset ∧ offset+n ≤ pairing.policy.poolBytes)
  constructor
  · rintro ⟨off,_,ha,hb⟩; exact ⟨off,ha,hb⟩
  · rintro ⟨off,ha,hb⟩
    exact ⟨off,List.mem_range.mpr (by change off+n ≤ 309 at hb; omega),ha,hb⟩
instance accessDecision (env : AddressUse.Env) (i : Instr) (s : MState) : Decidable (AccessAt pairing env i s) := by
  unfold AccessAt
  split
  · unfold indexedGuards
    split
    · split <;> infer_instance
    · infer_instance
  · split <;> try infer_instance
    all_goals try unfold ready
    all_goals infer_instance

def AccessSoundTrace : List Instr → AddressUse.Env → MState → Prop
  | [],_,_ => True
  | i::rest,env,s => (accessCheck entry.a env i s = true → AccessAt pairing env i s) ∧
      AccessSoundTrace rest (siteAfter env i) (Word.exec i s)

instance soundTraceDecision : (instructions : List Instr) → (env : AddressUse.Env) →
    (s : MState) → Decidable (AccessSoundTrace instructions env s)
  | [],_,_ => isTrue trivial
  | i::rest,env,s => by
    letI := soundTraceDecision rest (siteAfter env i) (Word.exec i s)
    unfold AccessSoundTrace
    infer_instance

theorem actual_empty_accessCheck_sound : AccessSoundTrace code entryEnv pairing.initial := by
  decide +kernel

theorem sound_at (instructions : List Instr) (env : AddressUse.Env) (initial : MState)
    (sound : AccessSoundTrace instructions env initial) (path : Word.Decodes instructions initial)
    (k : Nat) (before : k < instructions.length) (s : MState) (i : Instr)
    (reached : FragmentV1Machine.run k initial = some s)
    (decoded : decode (s.machine.mem.readLE s.machine.pc 4) = some i)
    (checked : accessCheck entry.a (traceEnv instructions env k) i s = true) :
    AccessAt pairing (traceEnv instructions env k) i s := by
  induction instructions generalizing env initial k with
  | nil => simp at before
  | cons head rest ih =>
    cases k with
    | zero =>
      have same : initial = s := Option.some.inj reached
      subst s
      have equal : head = i := Option.some.inj (path.1.symm.trans decoded)
      subst i
      exact sound.1 checked
    | succ k =>
      have tail : FragmentV1Machine.run k (Word.exec head initial) = some s := by
        simpa [FragmentV1Machine.run,Word.step_eq initial head path.1] using reached
      exact ih (siteAfter env head) (Word.exec head initial) sound.2 path.2 k
        (by simpa using before) tail checked

theorem accessCheck_sound_at_empty (k : Nat) (before : k < oldRun.fuel) (s : MState) (i : Instr)
    (reached : FragmentV1Machine.run k pairing.initial = some s)
    (decoded : decode (s.machine.mem.readLE s.machine.pc 4) = some i)
    (checked : accessCheck entry.a (typing.env k) i s = true) :
    AccessAt pairing (typing.env k) i s :=
  sound_at code entryEnv pairing.initial actual_empty_accessCheck_sound empty_decodes
    k before s i reached decoded checked

#print axioms actual_empty_accessCheck_sound
#print axioms accessCheck_sound_at_empty
end Layout.Dscan.AccessChecks
