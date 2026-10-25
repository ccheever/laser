import Validator.Showcase.LexerCore.RootRecovery.Ready
import Validator.Showcase.LexerCore.MemoryFacts

/-!
[inferred] One copy extends the restored prefix without altering earlier
records or the saved partition.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — restoration-prefix induction.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
open Hoare Hoare.Symbolic Validator.Lower
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

variable {a : EntryInput} {c t : Config}

theorem saved_indent_same (buffers : RootBuffers a c)
    (effect : ByteEffect (slotWrites a i) c.state t.state) (index : i < 5793) (j : Nat) (hj : j < 5793) :
    levelIndent t (savedBase a) j = levelIndent c (savedBase a) j := by
  have same (k : Nat) (hk : k < 5793*16) := region_copy_same buffers effect index
    (r := areaRegion a .saved) (area_member a .saved) rfl (by simp [areaRegion]) hk
  unfold levelIndent
  exact congrArg BitVec.toNat (readLE_region_same (r := areaRegion a .saved)
    (fun k hk => (same k hk).1) (by change 16*j+8 ≤ 5793*16; omega))

theorem earlier_indent_same (buffers : RootBuffers a c)
    (effect : ByteEffect (slotWrites a i) c.state t.state) (index : i < 5793) (earlier : j < i) :
    levelIndent t a.scratch j = levelIndent c a.scratch j := by
  have nowrap := (area_facts buffers .levels).nowrap
  change a.scratch.toNat+5793*16 ≤ 2^64 at nowrap
  unfold levelIndent
  congr 1
  apply readLE_congr
  intro k hk
  have addr : (a.scratch+BitVec.ofNat 64 (16*j)+BitVec.ofNat 64 k).toNat =
      a.scratch.toNat+16*j+k := by
    rw [BitVec.add_assoc,←BitVec.ofNat_add]
    simpa only [Nat.add_assoc] using add_toNat a.scratch (16*j+k) (by omega)
  exact (effect.1 _ (by simp only [slotWrites,ByteRange,addr]; omega)).1

theorem extend_copy (inv : CopyInv a c s count savedDepth next refusal badCol i)
    (inside : i < count) (effect : Effect LaserFragment.fn_935 c t (rootWrites a))
    (immutable : ImmutablePreserved lexerS3 a c.state.mem t.state.mem)
    (bytes : ByteEffect (slotWrites a i) c.state t.state)
    (modelMem : t.state.mem = (copyModel a c.state i).mem)
    (modelInit : t.state.initialized = (copyModel a c.state i).initialized)
    (reads : Inputs t (commonEnv a s count count savedDepth next refusal badCol)) :
    CopyInv a t s count savedDepth next refusal badCol (i+1) := by
  have slots := inv.ready.saved.2.1
  have index : i < 5793 := by omega
  have ready : Ready a t s count savedDepth next refusal badCol :=
    ⟨⟨context_of_immutable inv.ready.buffers.1 effect.1 bytes.2.1 immutable,
        effect.1 ▸ inv.ready.buffers.2⟩,
      Split.live_after inv.ready.live effect,effect.2.1.trans inv.ready.callers,inv.ready.bounded,reads,
      copy_token_prefix inv.ready.buffers bytes index inv.ready.tokens,
      copy_refusal_prefix inv.ready.buffers bytes index inv.ready.refs,
      copy_saved_stack inv.ready.buffers bytes index inv.ready.saved⟩
  refine ⟨ready,?_,?_⟩
  · intro j hj k hk
    by_cases old : j < i
    · exact bytes.2.1 _ (inv.prefixLevels j old k hk)
    · have eq : j = i := by omega
      subst j
      rw [modelInit]
      exact copy_initialized inv.ready.buffers index c.state k hk
  · intro j hj
    by_cases old : j < i
    · rw [earlier_indent_same inv.ready.buffers bytes index old,
        saved_indent_same inv.ready.buffers bytes index j (by omega)]
      exact inv.copied j old
    · have eq : j = i := by omega
      subst j
      rw [saved_indent_same inv.ready.buffers bytes index i index]
      unfold levelIndent
      rw [modelMem]
      have copied := copy_indent a c.state i
      simpa only [address_eq,areaBuffer,areaLayout,levelLayout,Nat.add_zero,Nat.mul_comm] using
        congrArg BitVec.toNat copied

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
