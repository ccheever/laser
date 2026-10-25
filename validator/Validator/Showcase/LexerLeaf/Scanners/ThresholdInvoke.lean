import Validator.Showcase.LexerLeaf.Scanners.ThresholdCall

/-!
[inferred] Both numeric threshold call sites can consume C1's universal summary.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — threshold call composition without a callee-body proof.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {c : Config} {i : BitVec 64}

theorem threshold_prepare (live : Live c) (arg dst : Name) (ba bd : Binding)
    (harg : c.frame.binding arg = .ok ba) (hread : c.frame.read c.state arg = .ok (.bits .w64 i))
    (hdst : c.frame.binding dst = .ok bd) (htype : bd.decl.ty = .int .w8 .unsigned .machine) :
    prepareCall lexerS3 c [dst] "threshold_digit" [.value (.local arg)] =
      .ok {thresholdCallee c dst i with todo := [.stmt LaserFragment.fn_937.body]} := by
  have noName : c.frame.function ≠ "threshold_digit" := by
    intro he
    have rank := live.rank
    rw [he] at rank
    contradiction
  have noCallers : c.callers.any (·.frame.function == "threshold_digit") = false := by
    apply List.any_eq_false.mpr
    intro caller hc
    have ne : caller.frame.function ≠ "threshold_digit" := by
      intro he
      have rank := live.ranks caller hc
      rw [he] at rank
      contradiction
    simp [ne]
  have noRec : (c.frame.function == "threshold_digit" || c.callers.any (·.frame.function == "threshold_digit")) = false := by simp [noName,noCallers]
  have bound := live.bounds ba (binding_member harg)
  have hread' : c.state.cells ba.cell = some (.bits .w64 i) := by
    cases he : c.state.cells ba.cell <;> simp_all [Frame.read,harg,Option.toExcept,Bind.bind,Except.bind]
  have hargFind : c.frame.bindings.find? (·.decl.name == arg) = some ba := by
    cases he : c.frame.bindings.find? (·.decl.name == arg) <;> simp_all [Frame.binding,Option.toExcept]
  have hd : distinct [dst] = true := by simp [distinct,List.eraseDups_cons]
  have ht : (bd.decl.ty == .int .w8 .unsigned .machine) = true := by rw [htype]; rfl
  simp only [prepareCall,noRec,Bool.false_eq_true,↓reduceIte,
    show lexerS3.function "threshold_digit" = .ok LaserFragment.fn_937 from rfl,
    show LaserFragment.fn_937.results = [.int .w8 .unsigned .machine] from rfl,
    Bind.bind,Except.bind,List.length_cons,List.length_nil,bne_self_eq_false,hd,Bool.not_true,Bool.or_false,
    List.mapM,List.mapM.loop,hdst,List.zip_cons_cons,List.zip_nil_right,List.all_cons,List.all_nil,ht,Bool.and_self,threshold_allocate]
  simp [show LaserFragment.fn_937.params = [.value "i@265"] from rfl,prepareArgs,prepareArg,reads,harg,
    Frame.write,Frame.read,Frame.binding,hargFind,thresholdFrame,thresholdCallee,FragmentV1.eval,State.setCell,
    hread',show ba.cell ≠ c.state.nextCell from by omega,show (Width.w64 == Width.w64) = true from rfl,
    htype,ht,show (Ty.int .w8 .unsigned .machine == Ty.int .w8 .unsigned .machine) = true from rfl,overlap,Ty.accepts,List.find?,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem call_threshold_digit (pool : Pool a c) (distinct : CellDistinct c.frame) (live : Live c)
    (arg dst : Name) (ba bd : Binding) (site : Site)
    (harg : c.frame.binding arg = .ok ba) (hread : c.frame.read c.state arg = .ok (.bits .w64 i))
    (hdst : c.frame.binding dst = .ok bd) (htype : bd.decl.ty = .int .w8 .unsigned .machine)
    (unprotected : dst ∉ readonly) :
    ∃ result t, Checked lexerS3 a (.call [dst] "threshold_digit" [.value (.local arg)] site) c .normal [] t ∧
      (result = thresholdValue i.toNat ∧ 48 ≤ result ∧ result ≤ 57) ∧ t.frame = c.frame ∧
      AllocReadEffect readonly c.frame c.state t.state ∧ c.frame.read t.state dst = .ok (u8 result) ∧
      (∀ name, name ≠ dst → c.frame.read t.state name = c.frame.read c.state name) := by
  let callee := thresholdCallee c dst i
  let Q : Nat → Prop := fun result => result = thresholdValue i.toNat ∧ 48 ≤ result ∧ result ≤ 57
  let pre : Assertion := fun d => d.frame.function = "threshold_digit" ∧ Entry LaserFragment.fn_937 callee d ∧
    Pool a d ∧ Inputs d [("i@265",.bits .w64 i)]
  have summary : Triple lexerS3 a pre LaserFragment.fn_937.body (returns fun vs t =>
      ∃ result, vs = [u8 result] ∧ Q result ∧ Effect LaserFragment.fn_937 callee t (fun _ => False)) := by
    apply triple_consequence (Simple.threshold_digit a callee i LaserFragment.fn_937 (by rfl)) (fun _ h => h)
    intro exit_ vs t h
    cases exit_ <;> simp only [Posts.at,returns] at h
    case returned =>
      obtain ⟨values,lo,hi,effect⟩ := h
      exact ⟨thresholdValue i.toNat,values,⟨rfl,lo,hi⟩,effect⟩
  have admitted : pre callee := ⟨rfl,⟨rfl,threshold_ready live⟩,threshold_pool pool,threshold_inputs c dst i⟩
  apply read_call c callee LaserFragment.fn_937 dst "threshold_digit" [.value (.local arg)] site u8 Q
    (.int .w8 .unsigned .machine) pre (threshold_prepare live arg dst ba bd harg hread hdst htype) rfl admitted summary
    rfl rfl rfl (by change c.state.nextCell ≤ c.state.nextCell+2; omega) ?_ ?_ rfl rfl (fun _ => rfl)
    distinct live.bounds bd hdst htype unprotected
  · intro cell hc
    simp [callee,thresholdCallee,State.setCell,show cell ≠ c.state.nextCell from by omega]
  · intro b hb
    change b ∈ (thresholdFrame c.state.nextCell _).bindings at hb
    simp only [thresholdFrame,List.mem_cons,List.mem_nil_iff,or_false] at hb
    rcases hb with rfl|rfl <;> dsimp <;> omega

#print axioms call_threshold_digit
end Validator.Showcase.FragmentV1.Lexer.Scanners
