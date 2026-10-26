import S4Shape.V2.EmitRuns
import S4Shape.EmitRuns
import S4Shape.EmitModels
import S4Shape.Cells

-- @ref LLP 0002.003#118-s4-the-route — exact flat emit refinement under the frozen entry predicate.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Showcase.FragmentV1.Lexer.Simple S4Shape.EmitProof V2.EmitProof
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000

private theorem emit_env_param (pair : Name × Value)
    (h : pair ∈ emitEnv kind begin finish col s) :
    pair.1 ∈ LaserFragment.fn_933.params.flatMap paramNames := by
  simp only [emitEnv,LexState.values,List.mem_append,List.mem_cons,List.mem_nil_iff,or_false] at h
  rcases h with (rfl | rfl | rfl | rfl) |
    (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) <;>
    simp [LaserFragment.fn_933,paramNames]

theorem emit_refines : EmitRefines := by
  intro af av c d pre entries same contract _tables
  rcases pre with ⟨s,kind,begin,finish,col,available,_entry,tokens,bounded,prefix_,credit,
    hkind,hbegin,hfinish,hcol,hroom,havailable,inputs⟩
  rcases same with ⟨_source,tok,_refs,_scratch,n,capacity,_bytes⟩
  have inputF : Inputs c (emitEnv kind begin finish col s) := inputs
  have inputV : Inputs d (emitEnv kind begin finish col s) := by
    intro pair hp
    exact (entries.formals _ (emit_env_param pair hp)).symm.trans (inputF pair hp)
  have buffer := entries.buffers ⟨"toks","Token",true⟩ (by simp [LaserFragment.fn_933])
  have tokensV : V2.EmitProof.VTokens av d := by
    refine ⟨contract, ?_⟩
    rw [← buffer, tokens.2]
    simp only [tokenBuffer, tok, capacity]
  have boundsF : EmitBounds af s kind begin finish col available :=
    ⟨tokens.1.1.1,tokens.1.1.2.2.1,bounded,credit,hkind,hbegin,hfinish,hcol,hroom,havailable⟩
  have boundsV : EmitBounds av s kind begin finish col available := by
    simpa only [EmitBounds,LexState.Bounded,Credit,← n,← capacity] using boundsF
  obtain ⟨frozen⟩ := S4Shape.EmitProof.frozen_run af c s kind begin finish col available entries.frozenReady tokens boundsF inputF
  obtain ⟨variant⟩ := V2.EmitProof.variant_run av d s kind begin finish col available entries.variantReady tokensV boundsV inputV
  have effectV : Effect shapeEmit d variant.exit
      (TokenRange af s.ntok (if s.nref = 0 then 1 else 0)) ["s@989.ntok"] := by
    simpa only [TokenRange,← tok] using variant.effect
  have formals : ∀ name ∈ LaserFragment.fn_933.params.flatMap paramNames,
      frozen.exit.frame.read frozen.exit.state name = variant.exit.frame.read variant.exit.state name := by
    intro name hp
    by_cases sameName : name = "s@989.ntok"
    · subst name
      have hf := frozen.values ("s@989.ntok",u64 (s.ntok+(if s.nref = 0 then 1 else 0))) (by simp [LexState.values])
      have hv := variant.values ("s@989.ntok",u64 (s.ntok+(if s.nref = 0 then 1 else 0))) (by simp [LexState.values])
      exact hf.trans hv.symm
    · obtain ⟨_,_,_,_,_,_,_,formalF,_⟩ := frozen.effect
      obtain ⟨_,_,_,_,_,_,_,formalV,_⟩ := variant.effect
      have unmodified : name ∉ ["s@989.ntok"] := by simpa using sameName
      have hpv : name ∈ shapeEmit.params.flatMap paramNames := by rw [V2.shapeEmit,flat_params]; exact hp
      exact (formalF name hp unmodified).trans
        ((entries.formals name hp).trans (formalV name hpv unmodified).symm)
  have cells := caller_cells_equal entries frozen.effect effectV formals
  have bytes : PublicEqual (Public af) frozen.exit variant.exit := by
    intro addr member
    obtain ⟨memory,initialized⟩ := emit_models_agree af av c d s kind begin finish col tok entries.memory addr member
    exact ⟨(congrFun frozen.memory addr).trans (memory.trans (congrFun variant.memory addr).symm),
      (congrFun frozen.initialized addr).trans (initialized.trans (congrFun variant.initialized addr).symm)⟩
  have ntok : localNat c "s@989.ntok" = s.ntok := by
    have read := inputs ("s@989.ntok",u64 s.ntok) (by simp [LexState.values])
    simp only [localNat,read,u64]
    apply Nat.mod_eq_of_lt
    have := bounded.1
    have := tokens.1.1.2.2.1
    omega
  have nref : localNat c "s@989.nref" = s.nref := by
    have read := inputs ("s@989.nref",u64 s.nref) (by simp [LexState.values])
    simp only [localNat,read,u64]
    apply Nat.mod_eq_of_lt
    have := bounded.2.1
    omega
  refine ⟨[],frozen.exit,variant.exit,frozen.checked.count,variant.checked.count,
    frozen.checked.segment,variant.checked.segment,frozen.checked.safe,variant.checked.safe,
    frozen.checked.immutable,variant.checked.immutable,bytes,formals,cells,?_,?_⟩
  · simpa only [ntok,nref] using frozen.effect
  · simpa only [ntok,nref] using effectV

#print axioms emit_refines
end S4Shape.V2
