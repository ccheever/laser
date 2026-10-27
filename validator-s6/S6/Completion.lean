import S6.SurfaceLemmas
import Validator.Showcase.FragmentV1Rules.SummaryCalls

-- @ref LLP 0002.003#4-sequence-gates-and-cost — budget-independent completion transfer, for RefinesAt.
namespace S6
open Validator.Showcase.FragmentV1 Hoare

theorem completed_unique (p : Program) (c : Config) (n m : Nat)
    (hn : (run p n c).outcome ≠ .exhausted) (hm : (run p m c).outcome ≠ .exhausted) :
    run p n c = run p m c := by
  exact (fuel_add p n c hn m).symm.trans (by simpa only [Nat.add_comm] using fuel_add p m c hm n)

/-- Close a scope-local return with its real final machine transition. -/
theorem checked_return_run (p : Program) (a : EntryInput) (stmt : Stmt) (c t : Config)
    (vs : List Value) (checked : Checked p a stmt c .returned vs t)
    (callers : c.callers = [])
    (types : vs.length = t.frame.results.length ∧
      (t.frame.results.zip vs).all (fun (ty,v) => ty.accepts v) = true) :
    ∃ fuel final, run p fuel {c with todo := .stmt stmt :: c.todo} = ⟨.returned vs,final⟩ ∧
      final.state = t.state ∧ final.frame = t.frame := by
  cases checked.segment with
  | returned path pending scope values =>
    have callers' : t.callers = [] := scope.trans callers
    let final := {t with todo := t.todo.tail}
    have halt : step p t = .halt (.returned vs) final := by
      simp only [step,perform,pending,performStmt,values,Bind.bind,Except.bind,returnValues,
        show (vs.length != t.frame.results.length) = false by simp [types.1],types.2,
        Bool.not_true,Bool.or_false,callers',Pure.pure,Except.pure,final,List.tail_cons]
      rfl
    refine ⟨checked.count+1,final,?_,rfl,rfl⟩
    rw [path.run_eq]
    simp only [run,halt]

end S6
