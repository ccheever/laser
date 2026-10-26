import S4Shape.V2.RootJoint.CallsReadCallers

-- @ref LLP 0002.003#118-s4-the-route — restore an external root beneath nested helper calls when its function name cannot be called by the helper path.
namespace S4Shape.V2.RootJoint.CallsNestedCallers
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
open S4Shape.Callee
open Hoare.Symbolic (bind_ok)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def appendCallers (saved : List Caller) (c : Config) : Config := {c with callers := c.callers ++ saved}

def DisjointCall (saved : List Caller) (name : Name) : Prop := saved.any (·.frame.function == name) = false

theorem prepare_append (prepared : prepareCall p c dst name args = .ok d) (absent : DisjointCall saved name) :
    prepareCall p (appendCallers saved c) dst name args = .ok (appendCallers saved d) := by
  unfold prepareCall at prepared ⊢
  simp only [appendCallers,List.any_append,DisjointCall] at absent ⊢
  simp only [absent,Bool.or_false]
  simp only [Bind.bind,Except.bind,Pure.pure,Except.pure] at prepared ⊢
  repeat' (split at prepared <;> (try simp_all [Bind.bind,Except.bind,Pure.pure,Except.pure]))
  all_goals cases prepared
  all_goals simp_all [appendCallers,List.cons_append,List.all_eq_true,List.any_eq_true]
  all_goals repeat' (split <;> (try simp_all [List.all_eq_true,List.any_eq_true]))
  all_goals grind

theorem return_append (returned : returnValues c values = .ok (.next d)) :
    returnValues (appendCallers saved c) values = .ok (.next (appendCallers saved d)) := by
  obtain ⟨caller,older,scope,arity,types,assigned,frame,todo,callers⟩ := Frames.returnValues_next c d values returned
  simp only [returnValues,appendCallers,scope,List.cons_append,arity,types,bne_self_eq_false,Bool.not_true,
    Bool.or_self,Bool.false_eq_true,ite_false,assigned,Bind.bind,Except.bind,Pure.pure,Except.pure]
  congr 2
  cases d
  simp_all

def CallHeadsDisjoint (saved : List Caller) (c : Config) : Prop :=
  ∀ dst name args site rest, c.todo = .stmt (.call dst name args site) :: rest → DisjointCall saved name

theorem performStmt_append (actual : performStmt p c stmt = .ok (.next d))
    (calls : ∀ dst name args site, stmt = .call dst name args site → DisjointCall saved name) :
    performStmt p (appendCallers saved c) stmt = .ok (.next (appendCallers saved d)) := by
  cases stmt with
  | call dst name args site =>
    obtain ⟨entered,prepared,done⟩ := bind_ok.mp actual
    cases done
    simp only [performStmt,prepare_append prepared (calls _ _ _ _ rfl),Bind.bind,Except.bind,Pure.pure,Except.pure]
  | ret es =>
    obtain ⟨values,evaluated,returned⟩ := bind_ok.mp actual
    simp only [performStmt,appendCallers,evaluated,Bind.bind,Except.bind]
    exact return_append returned
  | _ =>
    all_goals simp only [performStmt,appendCallers,Bind.bind,Except.bind,Pure.pure,Except.pure] at actual ⊢
    all_goals repeat' (split at actual <;> (try simp_all [appendCallers,Bind.bind,Except.bind,Pure.pure,Except.pure]))
    all_goals cases actual
    all_goals simp_all [appendCallers,Functor.map,Except.map]

theorem perform_append (actual : perform p c = .ok (.next d)) (calls : CallHeadsDisjoint saved c) :
    perform p (appendCallers saved c) = .ok (.next (appendCallers saved d)) := by
  cases todo : c.todo with
  | nil =>
    have emptyResults : c.frame.results.isEmpty = true := by
      by_cases empty : c.frame.results.isEmpty = true
      · exact empty
      · simp [perform,todo,empty] at actual
    have scope : c.callers ≠ [] := by
      intro empty
      simp only [perform,todo,emptyResults,empty,List.isEmpty_nil,ite_true] at actual
      cases actual
    have occupied : c.callers.isEmpty = false := by
      cases callers : c.callers with
      | nil => exact (scope callers).elim
      | cons caller older => rfl
    have returned : returnValues c [] = .ok (.next d) := by
      simpa only [perform,todo,emptyResults,ite_true,occupied,Bool.false_eq_true,ite_false] using actual
    have transported := return_append (saved := saved) returned
    cases callers : c.callers
    · exact (scope callers).elim
    · simpa only [perform,appendCallers,todo,emptyResults,callers,List.cons_append,List.isEmpty_cons,
        ite_true,Bool.false_eq_true,ite_false] using transported
  | cons task rest =>
    cases task with
    | stmt stmt =>
      have executed : performStmt p {c with todo := rest} stmt = .ok (.next d) := by simpa only [perform,todo] using actual
      have transported := performStmt_append (saved := saved) executed (by
        intro dst name args site same
        exact calls dst name args site rest (by rw [todo,same]))
      simpa only [perform,appendCallers,todo] using transported
    | _ =>
      all_goals simp only [perform,appendCallers,todo,Bind.bind,Except.bind,Pure.pure,Except.pure] at actual ⊢
      all_goals repeat' (split at actual <;> (try simp_all [appendCallers,Bind.bind,Except.bind,Pure.pure,Except.pure]))
      all_goals cases actual
      all_goals simp_all [appendCallers,Functor.map,Except.map]

theorem step_append (next : step p c = .next d) (calls : CallHeadsDisjoint saved c) :
    step p (appendCallers saved c) = .next (appendCallers saved d) := by
  have transported := perform_append (perform_of_next next) calls
  simp only [step,transported]

def DisjointThrough (p : Program) (saved : List Caller) (n : Nat) (c : Config) : Prop :=
  ∀ k middle, k < n → Steps p k c middle → CallHeadsDisjoint saved middle

theorem steps_append (path : Steps p n c d) (calls : DisjointThrough p saved n c) :
    Steps p n (appendCallers saved c) (appendCallers saved d) := by
  induction path with
  | refl => exact .refl _
  | cons first rest ih =>
    exact .cons (step_append first (calls 0 _ (by omega) (.refl _))) (ih (by
      intro k middle bound prefix_
      exact calls (k+1) middle (by omega) (.cons first prefix_)))

theorem safe_append (path : Steps p n c d) (calls : DisjointThrough p saved n c) (safe : AccessSafe p a n c) :
    AccessSafe p a n (appendCallers saved c) := by
  induction path with
  | refl => trivial
  | cons first rest ih =>
    simp only [AccessSafe,first] at safe
    simp only [AccessSafe,step_append first (calls 0 _ (by omega) (.refl _))]
    exact ⟨safe.1,ih (by intro k middle bound prefix_; exact calls (k+1) middle (by omega) (.cons first prefix_)) safe.2⟩

#print axioms steps_append
#print axioms safe_append
end S4Shape.V2.RootJoint.CallsNestedCallers
