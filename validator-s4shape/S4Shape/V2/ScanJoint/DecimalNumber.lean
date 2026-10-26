import S4Shape.V2.ScanJoint.DecimalEntry

-- @ref LLP 0002.003#118-s4-the-route — strengthen the existing paired numeric replay with protected reads and the same ordered store trace.
namespace S4Shape.V2.ScanJoint.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.V2.IdentProof
open ScanProgress (Sync)
open ScanProgress.Decimal
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {o : ScanProgress.Origin} {f v : Config} {current : LexState} {begin : Nat}

private theorem numeric_read_formals (h : CoreRules.ReadEffect numberKeep frame s t) :
    CoreRules.ReadEffect (LaserFragment.fn_934.params.flatMap paramNames) frame s t := by
  refine ⟨⟨h.1.1,h.1.2.1,h.1.2.2.1,rfl,h.1.2.2.2.2.1,?_⟩,h.2⟩
  intro name member
  apply h.1.2.2.2.2.2 name
  unfold numberKeep
  apply List.mem_append_left
  rwa [Scan.scan_readonly] at member

/-- This is the complete numeric interior at a synchronized cursor. Entry
routing, the overflow helper, and classification/emission are separate. -/
theorem number_pair (h : Sync o f v current begin)
    (beginF : Inputs f [("begin@1610",u64 begin)])
    (beginV : Inputs v [("begin@1610",u64 begin)]) :
    ∃ t u, NumberReplayResult o f v begin t u ∧
      Hoare.CoreRules.ReadEffect ScanProgress.Decimal.numberKeep f.frame f.state t.state ∧
      Hoare.CoreRules.ReadEffect ScanProgress.Decimal.numberKeep v.frame v.state u.state ∧
      PairedPath o {f with todo := .stmt ScanDecimal.arm :: f.todo}
        {v with todo := .stmt ScanProgress.Decimal.arm :: v.todo} t u := by
  have inputF : Inputs f (ScanDecimal.numberEnv begin begin o.finish) := by
    intro nv member
    simp only [ScanDecimal.numberEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact ScanDecimal.invariant_inputs h.frozenInv ("i@1393",u64 begin) (by simp)
    · exact beginF ("begin@1610",u64 begin) (by simp)
    · exact h.endRead ("end@1289",u64 o.finish) (by simp)
  have inputV : Inputs v (numberEnv begin begin o.finish) := by
    intro nv member
    simp only [numberEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact h.cursorRead ("i@1393",u64 begin) (by simp)
    · exact beginV ("begin@1610",u64 begin) (by simp)
    · exact h.header_inputs ("end@1289",u64 o.finish) (by simp)
  have sourceV : VSource o.av v := ⟨h.contract,h.variant_source,h.source_initialized⟩
  have upperV : o.finish ≤ o.av.n := by have := h.finish_bound; have := o.same.2.2.2.2.1; omega
  obtain ⟨t,readF,todoF,inputsF⟩ := frozen_number_prefix o.af f begin o.finish
    h.frozenLive.shape h.frozenLive.distinct h.frozenInv.1 inputF h.cursor_bound h.finish_bound
  obtain ⟨u,readV,todoV,inputsV⟩ := number_prefix o.av v begin o.finish
    h.variantLive.shape h.variantLive.distinct sourceV inputV h.cursor_bound upperV
  have bytes : BytesThrough o.af o.av f.state.mem v.state.mem o.finish := by
    intro i bound
    exact h.byte_eq i (by have := h.finish_bound; omega)
  have equal := numeric_snapshot_congr bytes begin h.cursor_bound
  obtain ⟨nf,stepsF,safeF,immutableF,frameF,callersF,effectF⟩ := readF
  obtain ⟨nv,stepsV,safeV,immutableV,frameV,callersV,effectV⟩ := readV
  have localF : Effect LaserFragment.fn_934 f t (fun _ => False) :=
    effect_of_read h.frozenLive frameF callersF (numeric_read_formals effectF)
  have localV : Effect shapeScan v u (fun _ => False) :=
    effect_of_read h.variantLive frameV callersV
      (by rw [ScanProgress.params_eq]; exact numeric_read_formals effectV)
  have memF : t.state.mem = f.state.mem := effectF.1.2.1
  have initF : t.state.initialized = f.state.initialized := effectF.1.2.2.1
  have memV : u.state.mem = v.state.mem := effectV.1.2.1
  have initV : u.state.initialized = v.state.initialized := effectV.1.2.2.1
  have joint := paired_read (o := o)
    (show ScanProgress.Path lexerS3 o.af {f with todo := .stmt ScanDecimal.arm :: f.todo} t from
      ⟨nf,stepsF,safeF,immutableF,frameF,callersF⟩)
    (show ScanProgress.Path shapeProgram o.av {v with todo := .stmt ScanProgress.Decimal.arm :: v.todo} u from
      ⟨nv,stepsV,safeV,immutableV,frameV,callersV⟩) localF localV
  refine ⟨t,u,⟨⟨nf,stepsF,safeF,immutableF,frameF,callersF⟩,
    ⟨nv,stepsV,safeV,immutableV,frameV,callersV⟩,todoF,todoV,inputsF,?_,?_,?_,localF,localV⟩,effectF,effectV,joint⟩
  · simpa only [numberValues,←equal.1,←equal.2] using inputsV
  · simpa only [PublicEqual,memF,initF,memV,initV] using h.memory
  · intro name member
    exact (localF.2.2.2.2.2.2.2.1 name member (by simp)).trans
      ((h.formals name member).trans (localV.2.2.2.2.2.2.2.1 name
        (by rw [ScanProgress.params_eq]; exact member) (by simp)).symm)


#print axioms number_pair
end S4Shape.V2.ScanJoint.Decimal
