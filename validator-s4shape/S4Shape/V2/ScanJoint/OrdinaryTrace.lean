import S4Shape.V2.ScanJoint.State
import S4Shape.Callee.LiteWire

-- @ref LLP 0002.003#118-s4-the-route — strengthen the unchanged-body replay with the actual ordered typed stores, without changing shared callee relations.
namespace S4Shape.V2.ScanJoint.HelperTrace
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee
open Lower.FragmentV1.Simulation
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {q : Program} {fn : Function} {P : EntryInput → Config → Prop}
variable {writes : EntryInput → Config → Addr → Prop} {mutable : List Name}
variable {i : Invocation q fn fn P}

def Stores (i : Invocation q fn fn P) (t u : Config) : Prop :=
  ∃ ws, ScanMemory.Trace i.frozen.state t.state ws ∧ ScanMemory.Trace i.variant.state u.state ws

def Related (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (i : Invocation q fn fn P) (t u : Config) : Prop :=
  Callee.Sync writes mutable i t u ∧ Stores i t u

theorem stores_trans (before : Stores i c d)
    (after_ : ∃ ws, ScanMemory.Trace c.state t.state ws ∧ ScanMemory.Trace d.state u.state ws) : Stores i t u := by
  obtain ⟨xs,firstF,firstV⟩ := before
  obtain ⟨ys,lastF,lastV⟩ := after_
  exact ⟨xs++ys,firstF.trans lastF,firstV.trans lastV⟩

theorem target_todo (paired : Callee.Sync writes mutable i t u)
    (todo : t.todo = active ++ i.frozen.todo) : u.todo = active ++ i.variant.todo := by
  obtain ⟨actual,_,first,second,_⟩ := paired.control
  have same : actual = active := List.append_cancel_right (first.symm.trans todo)
  simpa only [same] using second

theorem target_endpoint (paired : Callee.Sync writes mutable i c d)
    (after_ : Callee.Sync writes mutable i t u) (prefix_ : Prefix q i.av d u)
    (todo : t.todo = active ++ i.frozen.todo)
    (next : step q d = .next v) (tasks : v.todo = active ++ i.variant.todo)
    (callers : v.callers = d.callers) : u = v := by
  exact paths_same_continuation prefix_.steps (.single next)
    ((target_todo after_ todo).trans tasks.symm)
    (after_.variantEffect.2.1.trans (paired.variantEffect.2.1.symm.trans callers.symm))

theorem atomic_prefix (prefix_ : Prefix q a d u) (todo : d.todo = task :: rest) (atom : IsAtom task) (tasks : u.todo = rest) (scope : u.callers = d.callers) :
    ∃ v, step q d = .next v ∧ u = v := by
  obtain ⟨count,path,safe,immutable⟩ := prefix_
  cases path with
  | refl =>
    have bad : rest.length+1 = rest.length := by
      have sizes := congrArg List.length (todo.symm.trans tasks)
      simpa only [List.length_cons] using sizes
    omega
  | cons first tail =>
    have transfer : ¬ FrameTransfer d := by
      cases task with
      | stmt statement => cases statement <;> simp_all [IsAtom,FrameTransfer,todo]
      | _ => cases atom
    have preserved := Statements.preserves_frame transfer first
    exact ⟨_,first,paths_same_continuation (.cons first tail) (.single first)
      (tasks.trans (atom_next_todo atom todo first).symm) (scope.trans preserved.2.1.symm)⟩

theorem stored_trace (typed : fld.ty.accepts value = true)
    (allowed : AccessAllowed p a s ⟨b.region,b.role,true,addr,fld.ty.bytes,site⟩) :
    ScanMemory.Trace s (storedState s b fld addr value site) [⟨addr,fld.ty,value⟩] := by
  have nowrap : addr.toNat+fld.ty.bytes ≤ 2^64 := by
    obtain ⟨region,_,_,_,wrap,_,upper,_⟩ := allowed
    unfold Region.NoWrap at wrap
    change addr.toNat+fld.ty.bytes ≤ region.base.toNat+region.bytes at upper
    omega
  exact .store ⟨addr,fld.ty,value⟩ typed nowrap
    ⟨b.region,b.role,true,addr,fld.ty.bytes,site⟩ rfl rfl rfl rfl rfl rfl

theorem ordinary_traces (interface : SameInterface q) (regions : UsedRegions i)
    (pair : Callee.Sync writes mutable i c d)
    (ready : OrdinaryStep fn i.af (writes i.af i.frozen) mutable c.frame c.state before sf active)
    (todoF : c.todo = before ++ i.frozen.todo) (todoV : d.todo = before ++ i.variant.todo)
    (nonempty : active ≠ []) (supported : TasksSupported fn active) :
    ∃ t u, step lexerS3 c = .next t ∧ Nonempty (Prefix q i.av d u) ∧
      Callee.Sync writes mutable i t u ∧
      ∃ ws, ScanMemory.Trace c.state t.state ws ∧ ScanMemory.Trace d.state u.state ws := by
  obtain ⟨t,u,first,⟨prefix_⟩,after_⟩ := ready.replay interface regions pair todoF todoV nonempty supported
  have shape : t = {c with state := sf,todo := active ++ i.frozen.todo} :=
    Transition.next.inj (first.symm.trans (ready.actual todoF))
  have todoT : t.todo = active ++ i.frozen.todo := by rw [shape]
  refine ⟨t,u,first,⟨prefix_⟩,after_,?_⟩
  cases ready with
  | control control =>
    have second := (control.replay pair).actual todoV (p := q)
    have equal := target_endpoint pair after_ prefix_ todoT second rfl rfl
    exact ⟨[],by rw [shape]; exact .refl _,by rw [equal]; exact .refl _⟩
  | assign expression evaluated binding typed allowed
  | load access binding typed allowed
  | loadLane access binding typed allowed
  | checkAccess access nonemptyFields evaluated valid =>
    all_goals
      have tasks := target_todo after_ todoT
      obtain ⟨v,second,equal⟩ := atomic_prefix prefix_
        (by simpa only [List.cons_append] using todoV) (by trivial) tasks
        (after_.variantEffect.2.1.trans pair.variantEffect.2.1.symm)
      refine ⟨[],ScanMemory.step_silent_trace first ?_,?_⟩
      · simp only [ScanMemory.storeHead,todoF,List.cons_append]
      · rw [equal]
        exact ScanMemory.step_silent_trace second (by simp only [ScanMemory.storeHead,todoV,List.cons_append])
  | store access expression evaluated typed covered =>
    rename_i buffer expr field check b fld addr valueExpr value
    have transport := regions _ access.used _ (by simpa only [pair.frozenEffect.1] using access.descriptor)
    have addressV := pair.accessAddress interface access.declared access.expression
      access.allowed access.role access.image access.address
    have valueV := (pair.expression _ expression).symm.trans evaluated
    have second : step q d = .next {d with state := storedState d.state b fld addr value check.site,todo := active ++ i.variant.todo} := by
      simp only [step,perform,performStmt,todoV,List.cons_append,addressV,valueV,typed,storedState,
        Bind.bind,Except.bind,Pure.pure,Except.pure,Bool.not_true,Bool.false_eq_true,ite_false]
    have equal := target_endpoint pair after_ prefix_ todoT second rfl rfl
    exact ⟨_,by rw [shape]; exact stored_trace typed access.allowed,
      by rw [equal]; exact stored_trace typed (accessAllowed_replay_at transport pair access.allowed access.role access.image)⟩
  | storeLane access expression evaluated typed covered =>
    rename_i buffer expr check b addr valueExpr value
    have transport := regions _ access.used _ (by simpa only [pair.frozenEffect.1] using access.descriptor)
    have addressV := pair.laneAddress interface access.declared access.expression
      access.allowed access.role access.image access.address
    have valueV := (pair.expression _ expression).symm.trans evaluated
    have second : step q d = .next {d with state := storedState d.state b ⟨"$lane",0,.lane128⟩ addr value check.site,todo := active ++ i.variant.todo} := by
      simp only [step,perform,performStmt,todoV,List.cons_append,addressV,valueV,typed,storedState,Ty.bytes,
        Bind.bind,Except.bind,Pure.pure,Except.pure,Bool.not_true,Bool.false_eq_true,ite_false]
    have equal := target_endpoint pair after_ prefix_ todoT second rfl rfl
    exact ⟨_,by rw [shape]; exact stored_trace typed access.allowed,
      by rw [equal]; exact stored_trace typed (accessAllowed_replay_at transport pair access.allowed access.role access.image)⟩

theorem internal_traces (interface : SameInterface q) (regions : UsedRegions i)
    (source : OrdinarySource fn i.af i.frozen (writes i.af i.frozen) mutable) :
    InternalReplay lexerS3 q i.av (Related writes mutable i) (LocalStop i) := by
  intro n c d t final paired noCall next suffix_ stopped
  obtain ⟨pair,stores⟩ := paired
  obtain ⟨active,nonempty,todoF,todoV,supported⟩ := pair.control
  obtain ⟨count,reached⟩ := pair.reached
  obtain ⟨sf,after_,ready,remaining⟩ := source count n c t final active reached
    pair.frozenEffect.1 pair.frozenEffect.2.1 nonempty todoF supported noCall next suffix_ stopped
  obtain ⟨actual,u,first,prefix_,related,traces⟩ := ordinary_traces interface regions pair ready
    todoF todoV remaining (ready.supported supported)
  have same : actual = t := Transition.next.inj (first.symm.trans next)
  exact ⟨u,prefix_,same ▸ ⟨related,stores_trans stores traces⟩⟩

#print axioms internal_traces
end S4Shape.V2.ScanJoint.HelperTrace
