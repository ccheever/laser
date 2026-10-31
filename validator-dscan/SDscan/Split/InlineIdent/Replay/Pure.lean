import SDscan.Split.InlineIdent.Replay.Bits
import SShape.Split.Values.Scalar

/-! [inferred] Bitset demands suffice for unchanged scalar value instructions.
-- @ref LLP 0002.003#34-producers — interpret checked liveness through the existing scalar semantic theorem.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def ReplayLive (bits : Nat) (source target : Arm64.State) : Prop :=
  ∀ key, bits.testBit key = true → SShape.Split.Values.view source key = SShape.Split.Values.view target key

theorem replay_live_register (bits : Nat) (source target : Arm64.State) (equal : ReplayLive bits source target)
    (r : Fin 31) (needed : bits.testBit r.val = true) : source.x r = target.x r := by
  simpa only [SShape.Split.Values.view,SPromote.WordView.view,r.isLt,↓reduceDIte,Fin.eta] using equal r.val needed

theorem replay_live_flags (bits : Nat) (source target : Arm64.State) (equal : ReplayLive bits source target)
    (needed : bits.testBit 32 = true) : source.flags = target.flags :=
  SPromote.WordView.flagsWord_injective _ _ (equal 32 needed)

theorem replay_live_pure (before after : Nat) (instruction : Instr) (summary : SPromote.Static.Effects)
    (source target : Arm64.State) (equal : ReplayLive before source target)
    (checked : SPromote.Static.effects instruction = some summary)
    (eligible : SPromote.PureSound.supported instruction = true)
    (inputs : ∀ key ∈ summary.uses, before.testBit key = true)
    (carried : ∀ key, after.testBit key = true → key ∉ summary.definitions → before.testBit key = true)
    (stack : source.sp = target.sp) :
    ReplayLive after (Arm64.exec instruction source) (Arm64.exec instruction target) := by
  intro key needed
  let keys := summary.uses ++ (if key ∈ summary.definitions then [] else [key])
  have incoming : SShape.Split.Values.LiveEq keys source target := by
    intro other member
    rcases List.mem_append.mp member with used | preserved
    · exact equal other (inputs other used)
    · split at preserved
      · contradiction
      · rename_i unwritten
        have same : other = key := List.mem_singleton.mp preserved
        subst other
        exact equal key (carried key needed unwritten)
  have result := SShape.Split.Values.scalar_live keys [key] instruction summary source target incoming checked eligible
    (fun other member => List.mem_append_left _ member)
    (fun other member absent => by
      have same : other = key := List.mem_singleton.mp member
      subst other
      exact List.mem_append_right _ (by simp [absent])) stack
  exact result key (List.mem_singleton_self key)

#print axioms replay_live_pure
end SDscan.Split.InlineIdent
