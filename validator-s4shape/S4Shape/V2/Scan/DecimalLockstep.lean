import S4Shape.V2.Scan.FrozenDecimalNumber
import S4Shape.V2.Scan.DecimalSnapshot
import S4Shape.V2.Scan.Resources

/-!
[inferred] A concrete lockstep decimal chunk. Both programs execute their own
literal numeric arms to the overflow conditional; the existing source-byte
relation identifies their cursor and exponent outputs. No helper refinement or
whole scan completion is assumed by this chunk.
-- @ref LLP 0002.003#118-s4-the-route — per-instance decimal replay before overflow and common commit.
-/
namespace S4Shape.V2.ScanProgress.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.V2.IdentProof
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

variable {o : Origin} {f v : Config} {current : LexState} {begin : Nat}

def numberValues (o : Origin) (f : Config) (begin : Nat) : List (Name × Value) :=
  [("i@1393",u64 (numericEnd o.af f.state.mem begin o.finish)),
    ("begin@1610",u64 begin),("end@1289",u64 o.finish),
    ("exponent@2293",.bool (numericExponent o.af f.state.mem begin o.finish))]

structure NumberReplayResult (o : Origin) (f v : Config) (begin : Nat) (t u : Config) : Prop where
  frozenPath : Path lexerS3 o.af {f with todo := .stmt ScanDecimal.arm :: f.todo} t
  variantPath : Path shapeProgram o.av {v with todo := .stmt arm :: v.todo} u
  frozenTodo : t.todo = .stmt ScanDecimal.overflow :: .stmt ScanDecimal.kind :: f.todo
  variantTodo : u.todo = .stmt overflow :: .stmt kind :: v.todo
  frozenReads : Inputs t (numberValues o f begin)
  variantReads : Inputs u (numberValues o f begin)
  memory : PublicEqual (Public o.af) t u
  formals : ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
    t.frame.read t.state name = u.frame.read u.state name
  frozenEffect : Effect LaserFragment.fn_934 f t (fun _ => False)
  variantEffect : Effect shapeScan v u (fun _ => False)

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
theorem number_prefix_pair (h : Sync o f v current begin)
    (beginF : Inputs f [("begin@1610",u64 begin)])
    (beginV : Inputs v [("begin@1610",u64 begin)]) :
    ∃ t u, NumberReplayResult o f v begin t u := by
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
      (by rw [params_eq]; exact numeric_read_formals effectV)
  have memF : t.state.mem = f.state.mem := effectF.1.2.1
  have initF : t.state.initialized = f.state.initialized := effectF.1.2.2.1
  have memV : u.state.mem = v.state.mem := effectV.1.2.1
  have initV : u.state.initialized = v.state.initialized := effectV.1.2.2.1
  refine ⟨t,u,⟨⟨nf,stepsF,safeF,immutableF,frameF,callersF⟩,
    ⟨nv,stepsV,safeV,immutableV,frameV,callersV⟩,todoF,todoV,inputsF,?_,?_,?_,localF,localV⟩⟩
  · simpa only [numberValues,←equal.1,←equal.2] using inputsV
  · simpa only [PublicEqual,memF,initF,memV,initV] using h.memory
  · intro name member
    exact (localF.2.2.2.2.2.2.2.1 name member (by simp)).trans
      ((h.formals name member).trans (localV.2.2.2.2.2.2.2.1 name
        (by rw [params_eq]; exact member) (by simp)).symm)

#print axioms number_prefix_pair
end S4Shape.V2.ScanProgress.Decimal
