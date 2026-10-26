import S4Shape.V2.Scan.State
import S4Shape.Cells
import Validator.Showcase.LexerCore.SourceFacts

/-!
[inferred] Concrete resources for the remaining body transports. Extra unused
buffer descriptors are not silently treated as a frozen Context; the actual
source/token views and mapped caller cells are proved directly.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact initialized bytes and aliased cells at each scan checkpoint.
-/
namespace S4Shape.V2.ScanProgress
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000

private theorem source_public (source : Source af c) (i : Nat) (bound : i < af.n+64) :
    Public af (af.source + BitVec.ofNat 64 i) := by
  have nowrap := Scan.source_nowrap source
  have hi : i < 2^64 := by unfold Region.NoWrap at nowrap; dsimp [Scan.sourceRegion] at nowrap; omega
  have ha : af.source.toNat+i < 2^64 := by unfold Region.NoWrap at nowrap; dsimp [Scan.sourceRegion] at nowrap; omega
  have address : (af.source + BitVec.ofNat 64 i).toNat = af.source.toNat+i := by
    simp only [BitVec.toNat_add,BitVec.toNat_ofNat,Nat.mod_eq_of_lt hi,Nat.mod_eq_of_lt ha]
  refine ⟨Scan.sourceRegion af,Scan.sourceRegion_member af,by simp [Scan.sourceRegion],by simp [Scan.sourceRegion],?_⟩
  change af.source.toNat ≤ _ ∧ _ < af.source.toNat+(af.n+64)
  rw [address]
  constructor <;> omega

theorem Sync.source_bytes (h : Sync o f v current cursor) (i : Nat) (bound : i < o.af.n+64) :
    f.state.mem (o.af.source+BitVec.ofNat 64 i) = v.state.mem (o.av.source+BitVec.ofNat 64 i) ∧
    f.state.initialized (o.af.source+BitVec.ofNat 64 i) = v.state.initialized (o.av.source+BitVec.ofNat 64 i) := by
  have eq := h.memory _ (source_public h.frozenInv.1 i bound)
  simpa only [o.same.1] using eq

theorem Sync.source_initialized (h : Sync o f v current cursor) (i : Nat) (bound : i < o.av.n+64) :
    v.state.initialized (o.av.source+BitVec.ofNat 64 i) = true := by
  have boundF : i < o.af.n+64 := by simpa only [o.same.2.2.2.2.1] using bound
  exact (h.source_bytes i boundF).2.symm.trans (Scan.source_initialized h.frozenInv.1 i boundF)

theorem Sync.byte_eq (h : Sync o f v current cursor) (i : Nat) (bound : i < o.af.n+64) :
    byteAt o.af f.state.mem i = byteAt o.av v.state.mem i :=
  congrArg BitVec.toNat (h.source_bytes i bound).1

theorem Sync.caller_cells (h : Sync o f v current cursor) :
    ∀ cell, o.entries.cells.owns cell →
      f.state.cells cell = v.state.cells (o.entries.cells.rename cell) :=
  caller_cells_equal o.entries h.frozenEffect h.variantEffect h.formals

theorem Sync.variant_tokens (h : Sync o f v current cursor) :
    v.frame.buffer "toks" = .ok ⟨"toks","toks",.tokens,o.av.tokens,o.av.tokenCapacity,"Token",true⟩ := by
  have b := o.entries.buffers ⟨"toks","Token",true⟩ (by decide)
  rw [h.variantFrame,←b,o.ready.2.1.2]
  rw [o.same.2.1,o.same.2.2.2.2.2.1]

theorem Sync.source_fetch (h : Sync o f v current cursor) :
    Hoare.CoreRules.Symbolic.FetchSound shapeProgram o.av v.frame v.state.mem v.state.initialized
      (Hoare.CoreRules.Symbolic.byteFetch "b" o.av.source (o.av.n+64) v.state.mem) := by
  have member : Scan.sourceRegion o.av ∈ entryRegions shapeProgram o.av := by
    unfold entryRegions
    rw [entry_eq]
    exact List.mem_append_left _ (List.mem_cons_self)
  have nowrap := (h.contract.2.2.2.2.2.2.1 _ member).1
  have layout : shapeProgram.layout "u8" = .ok sourceLayout := by
    simp only [Program.layout,layouts_eq]
    rfl
  exact Hoare.CoreRules.Symbolic.byteFetch_sound shapeProgram o.av v.frame v.state.mem v.state.initialized
    "b" (Scan.sourceRegion o.av) h.variant_source layout member nowrap h.source_initialized

theorem Sync.source_lengths (h : Sync o f v current cursor) (name : Name) :
    Hoare.CoreRules.Symbolic.Sound (Scan.sourceLengths o.av name) (eval v.frame v.state (.len name)) := by
  intro value evaluated
  unfold Scan.sourceLengths at evaluated
  split at evaluated
  next eq =>
    subst name
    cases evaluated
    have hn : o.af.n ≤ 16777214 := h.frozenInv.1.1.1.1
    have len64 : o.av.n+64 < 2^64 := by have := o.same.2.2.2.2.1; omega
    simp [eval,h.variant_source,len64,u64,Bind.bind,Except.bind,Pure.pure,Except.pure]
  next => contradiction

#print axioms Sync.source_bytes
#print axioms Sync.source_initialized
#print axioms Sync.caller_cells
#print axioms Sync.source_fetch
end S4Shape.V2.ScanProgress
