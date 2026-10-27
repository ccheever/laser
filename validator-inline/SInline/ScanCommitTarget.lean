import SInline.ScanCommitPrepare
import SInline.ScanInlineEmit
import SInline.EmitModel

-- @ref LLP 0002.003#118-s4-the-route — execute the entire actual scanner commit, including snapshots, cloned emit, initialized stores and caller continuation.
namespace SInline.ScanCommitTarget
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open S4Shape.EmitProof S4Shape.V2.ScanValues S4Shape.V2.ScanValues.Commit Sites
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

theorem execute (a : EntryInput) (c : Config) (initial current : LexState)
    (cursor next finish kind depth available : Nat) (rest : List Task)
    (live : LiveFrame inlineScan c) (tokens : S4Shape.V2.EmitProof.VTokens a c)
    (inputs : Inputs c (({current with depth := depth} : LexState).values "s@1319" ++
      ScanSplit.Commit.extras next cursor finish kind (cursor-initial.base+1)))
    (seenBound : current.seen < 2^64) (seenSize : current.seen+1 ≤ 9007199254740991)
    (ordered : current.base ≤ cursor) (bound : cursor ≤ 16777214)
    (bounds : EmitBounds a (ScanSplit.Commit.preEmit current kind depth) kind cursor next
      (cursor-current.base+1) available)
    (todo : c.todo = (tasks []).map (CodeContext.task ScanCode.rewrite) ++ rest) :
    ∃ t, S4Shape.V2.ScanProgress.Path inlineProgram a c t ∧ LiveFrame inlineScan t ∧
      Effect inlineScan c t (TokenRange a current.ntok (if current.nref = 0 then 1 else 0)) scanMutable ∧
      t.todo = rest ∧
      (∀ name ∈ S4Shape.V2.shapeScan.locals.map (·.name), name ∈ commitKeep → name ≠ "s@1319.ntok" →
        t.frame.read t.state name = c.frame.read c.state name) ∧
      Inputs t (({ScanSplit.Commit.preEmit current kind depth with
        ntok := current.ntok+(if current.nref = 0 then 1 else 0)}).values "s@1319") ∧
      t.state.mem = (flatModel a c.state (ScanSplit.Commit.preEmit current kind depth)
        kind cursor next (cursor-current.base+1)).mem ∧
      t.state.initialized = (flatModel a c.state (ScanSplit.Commit.preEmit current kind depth)
        kind cursor next (cursor-current.base+1)).initialized := by
  obtain ⟨middle,prefix_,middleLive,frame,localEffect,middleInputs,middleTodo⟩ := ScanCommitPrepare.prepare a c initial current
    cursor next finish kind depth rest live inputs seenBound seenSize ordered bound todo
  let s := ScanSplit.Commit.preEmit current kind depth
  have stateInputs : Inputs middle (s.values "s@1319") := middleInputs.append.1
  have value0 : eval middle.frame middle.state (valueArgument emit00 0) = .ok (u32 kind) :=
    middleInputs ("kind@1773",u32 kind) (by simp [ScanSplit.Commit.extras])
  have value1 : eval middle.frame middle.state (valueArgument emit00 1) = .ok (u64 cursor) :=
    middleInputs ("begin@1610",u64 cursor) (by simp [ScanSplit.Commit.extras])
  have value2 : eval middle.frame middle.state (valueArgument emit00 2) = .ok (u64 next) :=
    middleInputs ("i@1393",u64 next) (by simp [ScanSplit.Commit.extras])
  have baseRead : middle.frame.read middle.state "s@1319.base" = .ok (u64 current.base) := by
    exact stateInputs ("s@1319.base",u64 current.base) (by simp [s,ScanSplit.Commit.preEmit,ScanSplit.Commit.classified,LexState.values])
  have beginRead : middle.frame.read middle.state "begin@1610" = .ok (u64 cursor) := value1
  have value3 : eval middle.frame middle.state (valueArgument emit00 3) = .ok (u64 (cursor-current.base+1)) := by
    change eval middle.frame middle.state Column.value = _
    simp [Column.value,Column.difference,Showcase.FragmentV1.eval,beginRead,baseRead,u64,Hoare.CoreRules.unsigned_sub,Hoare.CoreRules.unsigned_add,
      Width.bits,Hoare.CoreRules.ofNat64_sub cursor current.base (by omega) ordered,←BitVec.ofNat_add,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
  have middleTokens : S4Shape.V2.EmitProof.VTokens a middle := by
    refine ⟨?_,?_⟩
    · rw [localEffect.2.1]; exact tokens.1
    · rw [frame]; exact tokens.2
  have oldLookup := S4Shape.V2.EmitProof.token_lookup_v middleTokens
  have lookup : StoreLookupSound inlineProgram a middle.frame (Simple.tokenLookup a) :=
    ⟨oldLookup.address,oldLookup.allowed,oldLookup.immutable⟩
  obtain ⟨t,_,emitted,path,afterLive,_,_,afterTodo,afterInputs,kept,memory,initialized⟩ :=
    ScanInlineEmit.call_resources emit00 emit00Certificate emit00_arguments rfl a middle s kind cursor next
      (cursor-current.base+1) available middleLive lookup
      (S4Shape.V2.EmitProof.token_lengths_v middleTokens) (S4Shape.V2.EmitProof.token_nowrap_v middleTokens)
      bounds stateInputs value0 value1 value2 value3 middleTodo
  have prefixEffect : Effect inlineScan c middle (fun _ => False) scanMutable :=
    effect_of_local_except live frame prefix_.callers localEffect (by decide +kernel)
  have emitEffect : Effect inlineScan middle t
      (TokenRange a current.ntok (if current.nref = 0 then 1 else 0)) scanMutable := by
    have law : Effect inlineScan middle t (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) scanMutable :=
      emitted.allow_mutable (by simp [scanMutable])
    simpa only [s,ScanSplit.Commit.preEmit,ScanSplit.Commit.classified] using law
  have flat := SInline.Emit.flat_bytes a c.state middle.state s kind cursor next (cursor-current.base+1)
    ⟨localEffect.2.1.symm,localEffect.2.2.1.symm⟩
  refine ⟨t,prefix_.trans path,afterLive,
    (prefixEffect.weaken (fun _ h => h.elim)).trans emitEffect,afterTodo,?_,?_,?_,?_⟩
  · intro name member protected_ other
    exact (kept name member other).trans (by rw [frame]; exact localEffect.2.2.2.2.2 name protected_)
  · simpa only [s,ScanSplit.Commit.preEmit,ScanSplit.Commit.classified] using afterInputs
  · exact memory.trans flat.memory.symm
  · exact initialized.trans flat.initialized.symm

#print axioms execute
end SInline.ScanCommitTarget
