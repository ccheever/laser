import S6.Helpers.TemplateReplay

-- @ref LLP 0002.003.001#8-the-s6-pilot — continuation replay parameterized by exactly the currently writable local names.
namespace S6.Pilot.ScopedReplay
open Validator.Showcase.FragmentV1 S6.Surface
open S6.Pilot.ScopeTemplate (LoanFree)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
variable {loans writes : List String}
variable {layouts ls : List Layout} {p : S6.Surface.Program}

def PureValue {loans : List String} (layouts : List Layout) (p : S6.Surface.Program) (c : Context) (e : S6.Surface.Expr) (v : Val) : Prop :=
  ∀ readonly, ExprPath layouts p e ⟨c,loans,readonly⟩ v ⟨c,loans,readonly⟩

def TemplateWritable {writes : List String} (readonly : List String) : Prop := ∀ name ∈ writes, name ∉ readonly

def ResumePath (layouts : List Layout) (p : S6.Surface.Program) (suffix : List S6.Surface.Stmt)
    (flow : Flow) (middle : Scope) (out : Flow) (final : Scope) : Prop :=
  match flow with
  | .normal => BodyPath layouts p suffix middle out final
  | _ => flow = out ∧ middle = final

def TemplateReplay {loans writes : List String} (layouts : List Layout) (p : S6.Surface.Program) (ss : List S6.Surface.Stmt)
    (c : Context) (flow : Flow) (t : Context) : Prop :=
  ∀ readonly, TemplateWritable (writes := writes) readonly → ∀ suffix,
    ∃ afterReadonly, TemplateWritable (writes := writes) afterReadonly ∧
      ∀ out final, ResumePath layouts p suffix flow ⟨t,loans,afterReadonly⟩ out final →
        BodyPath layouts p (ss ++ suffix) ⟨c,loans,readonly⟩ out final

theorem writable_filter (safe : TemplateWritable (writes := writes) readonly) :
    TemplateWritable (writes := writes) (readonly.filter (· != n)) := by
  intro name member present
  exact safe name member (List.mem_filter.mp present).1

theorem writable_aux (safe : TemplateWritable (writes := writes) readonly) (fresh : n ∉ writes) :
    TemplateWritable (writes := writes) (n :: readonly.filter (· != n)) := by
  intro name member present
  rcases List.mem_cons.mp present with equal | old
  · subst name; exact fresh member
  · exact safe name member (List.mem_filter.mp old).1

theorem writable_allowed [LoanFree loans n] (safe : TemplateWritable (writes := writes) readonly) (root : n ∈ writes) :
    (readonly.contains n || loans.contains n) = false := by
  simp only [LoanFree.clear (loans := loans) (name := n),Bool.or_false]
  simpa using safe n root

namespace PureValue

theorem trans (value : PureValue (loans := loans) layouts p c e v) (same : (Except.ok v : S6.Surface.EvalM Val) = .ok w) :
    PureValue (loans := loans) layouts p c e w := by cases same; exact value

theorem var [LoanFree loans name] (read : c.read name = .ok v) : PureValue (loans := loans) layouts p c (.var name) v := by
  intro readonly
  exact ExprPath.var (by simpa only [machineRead,LoanFree.clear (loans := loans) (name := name),Bool.false_eq_true,↓reduceIte] using read)

theorem num (bound : n ≤ k.max) : PureValue (loans := loans) layouts p c (.num k n) (Val.nat k n) := by
  intro readonly
  exact ExprPath.num bound

theorem noneSize : PureValue (loans := loans) layouts p c .noneSize (.optionSize none) := by
  intro readonly stack
  exact .next rfl .refl

theorem someSize (value : PureValue (loans := loans) layouts p c arg (Val.nat .size n)) :
    PureValue (loans := loans) layouts p c (.someSize arg) (.optionSize (some (BitVec.ofNat 64 n))) := by
  intro readonly
  exact ExprPath.unary (expr := .someSize arg) (op := .someSize) (value readonly) rfl (by intro stack; rfl)

theorem nat_binary [Unsigned k] (left : PureValue (loans := loans) layouts p c lhs (Val.nat k x))
    (right : PureValue (loans := loans) layouts p c rhs (Val.nat k y))
    (notAnd : (op == .andThen) = false) (notOr : (op == .orElse) = false)
    (operation : checkedBinary op (Val.nat k x) (Val.nat k y) = .ok result) :
    PureValue (loans := loans) layouts p c (.binary op lhs rhs) result := by
  intro readonly
  exact ExprPath.binary (left readonly) (right readonly) notAnd notOr operation

end PureValue

namespace TemplateReplay

theorem to_path (run : TemplateReplay (writes := writes) (loans := loans) layouts p ss c flow t) (safe : TemplateWritable (writes := writes) readonly) :
    ∃ afterReadonly, TemplateWritable (writes := writes) afterReadonly ∧
      BodyPath layouts p ss ⟨c,loans,readonly⟩ flow ⟨t,loans,afterReadonly⟩ := by
  obtain ⟨afterReadonly,afterSafe,path⟩ := run readonly safe []
  refine ⟨afterReadonly,afterSafe,?_⟩
  cases flow with
  | normal => simpa using path _ _ BodyPath.nil
  | returned v => simpa using path _ _ ⟨rfl,rfl⟩
  | breakLoop => simpa using path _ _ ⟨rfl,rfl⟩
  | continueLoop => simpa using path _ _ ⟨rfl,rfl⟩

theorem nil : TemplateReplay (writes := writes) (loans := loans) layouts p [] c .normal c := by
  intro readonly safe suffix
  exact ⟨readonly,safe,fun _ _ path => path⟩

theorem letMut (value : PureValue (loans := loans) layouts p c e v)
    (rest : TemplateReplay (writes := writes) (loans := loans) layouts p ss (c.set n v) flow final) :
    TemplateReplay (writes := writes) (loans := loans) layouts p (.letMut n e :: ss) c flow final := by
  intro readonly safe suffix
  obtain ⟨afterReadonly,afterSafe,path⟩ := rest (readonly.filter (· != n)) (writable_filter safe) suffix
  exact ⟨afterReadonly,afterSafe,fun out last resume => BodyPath.letMut (value readonly) (path out last resume)⟩

theorem binding (value : PureValue (loans := loans) layouts p c e v)
    (rest : TemplateReplay (writes := writes) (loans := loans) layouts p ss (c.set n v) flow final)
    (fresh : mutable_ = true ∨ n ∉ writes := by decide) :
    TemplateReplay (writes := writes) (loans := loans) layouts p (.binding mutable_ n ty e :: ss) c flow final := by
  intro readonly safe suffix
  let bound := if mutable_ then readonly.filter (· != n) else n :: readonly.filter (· != n)
  have permitted : TemplateWritable (writes := writes) bound := by
    rcases fresh with rfl | fresh
    · exact writable_filter safe
    · cases mutable_ <;> first | exact writable_filter safe | exact writable_aux safe fresh
  obtain ⟨afterReadonly,afterSafe,path⟩ := rest bound permitted suffix
  exact ⟨afterReadonly,afterSafe,fun out last resume => BodyPath.binding (value readonly) (path out last resume)⟩

theorem branch (test : PureValue (loans := loans) layouts p c e (.bool b))
    (body : TemplateReplay (writes := writes) (loans := loans) layouts p ((if b then yes else no) ++ ss) c flow final) :
    TemplateReplay (writes := writes) (loans := loans) layouts p (.branch e yes no :: ss) c flow final := by
  intro readonly safe suffix
  obtain ⟨afterReadonly,afterSafe,path⟩ := body readonly safe suffix
  refine ⟨afterReadonly,afterSafe,?_⟩
  intro out last resume
  apply BodyPath.branch (test readonly)
  simpa only [List.append_eq,List.append_assoc] using path out last resume

theorem elseIf (body : TemplateReplay (writes := writes) (loans := loans) layouts p (.branch e yes [next] :: ss) c flow final) :
    TemplateReplay (writes := writes) (loans := loans) layouts p (.elseIf e yes next :: ss) c flow final := by
  intro readonly safe suffix
  obtain ⟨afterReadonly,afterSafe,path⟩ := body readonly safe suffix
  refine ⟨afterReadonly,afterSafe,?_⟩
  intro out last resume stack
  have run := path out last resume stack
  cases run with
  | next step rest => exact .next step rest

theorem earlyReturn (value : PureValue (loans := loans) layouts p c e v) :
    TemplateReplay (writes := writes) (loans := loans) layouts p (.earlyReturn e :: ss) c (.returned v) c := by
  intro readonly safe suffix
  refine ⟨readonly,safe,?_⟩
  intro out final resume
  obtain ⟨rfl,rfl⟩ := resume
  exact BodyPath.earlyReturn (value readonly)

theorem continueLoop : TemplateReplay (writes := writes) (loans := loans) layouts p (.continueLoop :: ss) c .continueLoop c := by
  intro readonly safe suffix
  refine ⟨readonly,safe,?_⟩
  intro out final resume
  obtain ⟨rfl,rfl⟩ := resume
  exact BodyPath.continueLoop

theorem append (first : TemplateReplay (writes := writes) (loans := loans) layouts p pre c .normal middle)
    (last : TemplateReplay (writes := writes) (loans := loans) layouts p suffix middle flow final) :
    TemplateReplay (writes := writes) (loans := loans) layouts p (pre ++ suffix) c flow final := by
  intro readonly safe tail
  obtain ⟨middleReadonly,middleSafe,firstPath⟩ := first readonly safe (suffix ++ tail)
  obtain ⟨afterReadonly,afterSafe,lastPath⟩ := last middleReadonly middleSafe tail
  refine ⟨afterReadonly,afterSafe,?_⟩
  intro out last resume
  simpa only [List.append_assoc] using firstPath out last (lastPath out last resume)

theorem invoke (call : ∀ readonly, TemplateWritable (writes := writes) readonly →
      ExprPath layouts p (.call name args) ⟨c,loans,readonly⟩ .unit ⟨middle,loans,readonly⟩)
    (rest : TemplateReplay (writes := writes) (loans := loans) layouts p ss middle flow final) :
    TemplateReplay (writes := writes) (loans := loans) layouts p (.invoke name args :: ss) c flow final := by
  intro readonly safe suffix
  obtain ⟨afterReadonly,afterSafe,path⟩ := rest readonly safe suffix
  exact ⟨afterReadonly,afterSafe,fun out last resume => BodyPath.invoke (call readonly safe) (path out last resume)⟩

theorem addAssign [LoanFree loans name] (read : c.read name = .ok x) (value : PureValue (loans := loans) layouts p c e y)
    (sum : checkedBinary .add x y = .ok v)
    (rest : TemplateReplay (writes := writes) (loans := loans) layouts p ss (c.set name v) flow final)
    (root : name ∈ writes := by decide) :
    TemplateReplay (writes := writes) (loans := loans) layouts p (.addAssign (.local name) e :: ss) c flow final := by
  intro readonly safe suffix
  obtain ⟨afterReadonly,afterSafe,path⟩ := rest readonly safe suffix
  exact ⟨afterReadonly,afterSafe,fun out last resume =>
    BodyPath.addLocal (writable_allowed safe root) read (value readonly) sum (path out last resume)⟩

theorem add_local [Unsigned k] [LoanFree loans name] (read : c.read name = .ok (Val.nat k x))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) (literal : y ≤ k.max) (bound : x+y ≤ k.max)
    (rest : TemplateReplay (writes := writes) (loans := loans) layouts p ss (c.set name (Val.nat k (x+y))) flow final)
    (root : name ∈ writes := by decide) :
    TemplateReplay (writes := writes) (loans := loans) layouts p (.addAssign (.local name) (.num k y) :: ss) c flow final := by
  intro readonly safe suffix
  obtain ⟨afterReadonly,afterSafe,path⟩ := rest readonly safe suffix
  refine ⟨afterReadonly,afterSafe,?_⟩
  intro out last resume
  apply BodyPath.addLocal (writable_allowed safe root) read (ExprPath.num literal)
    ((checked_nat k x y hx hy).trans (by simp [bound])) (path out last resume)

theorem sub_local [Unsigned k] [LoanFree loans name] (read : c.read name = .ok (Val.nat k x))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) (literal : y ≤ k.max) (bound : y ≤ x)
    (rest : TemplateReplay (writes := writes) (loans := loans) layouts p ss (c.set name (Val.nat k (x-y))) flow final)
    (root : name ∈ writes := by decide) :
    TemplateReplay (writes := writes) (loans := loans) layouts p (.subAssign (.local name) (.num k y) :: ss) c flow final := by
  intro readonly safe suffix
  obtain ⟨afterReadonly,afterSafe,path⟩ := rest readonly safe suffix
  refine ⟨afterReadonly,afterSafe,?_⟩
  intro out last resume
  apply BodyPath.subLocal (writable_allowed safe root) read (ExprPath.num literal)
    ((checked_nat k x y hx hy).trans (by simp [bound])) (path out last resume)

theorem store (integer : PureValue (loans := loans) layouts p c indexExpr (Val.nat .size index))
    (small : index < 2^64)
    (target : address layouts c buffer index field true = .ok (descriptor,fld,addr))
    (value : PureValue (loans := loans) layouts p c rhs (.scalar .u32 raw)) (typed : fld.ty.accepts raw = true)
    (rest : TemplateReplay (writes := writes) (loans := loans) layouts p ss
      {c with heap := ({c.heap with mem := raw.write c.heap.mem addr}).markInitialized addr fld.ty.bytes} flow final) :
    TemplateReplay (writes := writes) (loans := loans) layouts p (.set (.element buffer indexExpr field) rhs :: ss) c flow final := by
  intro readonly safe suffix
  obtain ⟨afterReadonly,afterSafe,path⟩ := rest readonly safe suffix
  refine ⟨afterReadonly,afterSafe,?_⟩
  intro out last resume
  apply BodyPath.setElement (integer readonly) (nat_value .size index small) target (value readonly)
    (by simp [Target.write,typed,Bind.bind,Except.bind,Pure.pure,Except.pure]) (path out last resume)

end TemplateReplay
end S6.Pilot.ScopedReplay

namespace S6.Pilot.ScopedReplay
open Validator.Showcase.FragmentV1 S6.Surface
open S6.Pilot.ScopeTemplate (LoanFree)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
variable {loans writes : List String}
variable {layouts ls : List Layout} {p : S6.Surface.Program}

variable [Unsigned k]

theorem pure_nat_eq (left : PureValue (loans := loans) ls p c lhs (Val.nat k x)) (right : PureValue (loans := loans) ls p c rhs (Val.nat k y))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) :
    PureValue (loans := loans) ls p c (.binary .eq lhs rhs) (.bool (x == y)) := by
  intro readonly
  exact ExprPath.nat_binary (left readonly) (right readonly) rfl rfl hx hy rfl

theorem pure_nat_ne (left : PureValue (loans := loans) ls p c lhs (Val.nat k x)) (right : PureValue (loans := loans) ls p c rhs (Val.nat k y))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) :
    PureValue (loans := loans) ls p c (.binary .ne lhs rhs) (.bool (x != y)) := by
  intro readonly
  exact ExprPath.nat_binary (left readonly) (right readonly) rfl rfl hx hy rfl

theorem pure_nat_lt (left : PureValue (loans := loans) ls p c lhs (Val.nat k x)) (right : PureValue (loans := loans) ls p c rhs (Val.nat k y))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) :
    PureValue (loans := loans) ls p c (.binary .lt lhs rhs) (.bool (x < y)) := by
  intro readonly
  exact ExprPath.nat_binary (left readonly) (right readonly) rfl rfl hx hy rfl

theorem pure_nat_le (left : PureValue (loans := loans) ls p c lhs (Val.nat k x)) (right : PureValue (loans := loans) ls p c rhs (Val.nat k y))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) :
    PureValue (loans := loans) ls p c (.binary .le lhs rhs) (.bool (x ≤ y)) := by
  intro readonly
  exact ExprPath.nat_binary (left readonly) (right readonly) rfl rfl hx hy rfl

theorem pure_nat_ge (left : PureValue (loans := loans) ls p c lhs (Val.nat k x)) (right : PureValue (loans := loans) ls p c rhs (Val.nat k y))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) :
    PureValue (loans := loans) ls p c (.binary .ge lhs rhs) (.bool (x ≥ y)) := by
  intro readonly
  exact ExprPath.nat_binary (left readonly) (right readonly) rfl rfl hx hy rfl

theorem pure_nat_add (left : PureValue (loans := loans) ls p c lhs (Val.nat k x)) (right : PureValue (loans := loans) ls p c rhs (Val.nat k y))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) (bound : x+y ≤ k.max) :
    PureValue (loans := loans) ls p c (.binary .add lhs rhs) (Val.nat k (x+y)) := by
  intro readonly
  exact ExprPath.nat_binary (left readonly) (right readonly) rfl rfl hx hy (by simp [bound])

theorem pure_nat_sub (left : PureValue (loans := loans) ls p c lhs (Val.nat k x)) (right : PureValue (loans := loans) ls p c rhs (Val.nat k y))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) (bound : y ≤ x) :
    PureValue (loans := loans) ls p c (.binary .sub lhs rhs) (Val.nat k (x-y)) := by
  intro readonly
  exact ExprPath.nat_binary (left readonly) (right readonly) rfl rfl hx hy (by simp [bound])

theorem pure_local_eq [LoanFree loans name] (read : c.read name = .ok (Val.nat k x))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) (literal : y ≤ k.max) :
    PureValue (loans := loans) ls p c (.binary .eq (.var name) (.num k y)) (.bool (x == y)) :=
  pure_nat_eq (loans := loans) (PureValue.var (loans := loans) read) (PureValue.num (loans := loans) literal) hx hy

theorem pure_local_eq_false [LoanFree loans name] (read : c.read name = .ok (Val.nat k x))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) (literal : y ≤ k.max) (different : x ≠ y) :
    PureValue (loans := loans) ls p c (.binary .eq (.var name) (.num k y)) (.bool false) :=
  (pure_local_eq (loans := loans) read hx hy literal).trans (by simp [different])

theorem pure_andThen (left : PureValue (loans := loans) ls p c lhs (.bool a)) (right : PureValue (loans := loans) ls p c rhs (.bool b)) :
    PureValue (loans := loans) ls p c (.binary .andThen lhs rhs) (.bool (a && b)) := by
  intro readonly
  exact ExprPath.andThen (left readonly) (right readonly)

theorem pure_orElse (left : PureValue (loans := loans) ls p c lhs (.bool a)) (right : PureValue (loans := loans) ls p c rhs (.bool b)) :
    PureValue (loans := loans) ls p c (.binary .orElse lhs rhs) (.bool (a || b)) := by
  intro readonly
  exact ExprPath.orElse (left readonly) (right readonly)

theorem pure_conditional (test : PureValue (loans := loans) ls p c e (.bool b))
    (selected : PureValue (loans := loans) ls p c (if b then yes else no) value) :
    PureValue (loans := loans) ls p c (.conditional e yes no) value := by
  intro readonly
  exact ExprPath.conditional (test readonly) (selected readonly)

end S6.Pilot.ScopedReplay

namespace S6.Pilot.ScopedReplay
open Validator.Showcase.FragmentV1 S6.Surface
open S6.Pilot.ScopeTemplate (LoanFree)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
variable {loans writes : List String}
variable {layouts ls : List Layout} {p : S6.Surface.Program}

def PureClauses {loans : List String} (layouts : List Layout) (p : S6.Surface.Program) (c : Context) (inv : List S6.Surface.Expr) : Prop :=
  ∀ clause ∈ inv, PureValue (loans := loans) layouts p c clause (.bool true)

def LoopReplay {loans writes : List String} (layouts : List Layout) (p : S6.Surface.Program) (e : S6.Surface.Expr) (inv : List S6.Surface.Expr) (rank : S6.Surface.Expr)
    (body rest : List S6.Surface.Stmt) (previous : Option Int) (c : Context) (flow : Flow) (t : Context) : Prop :=
  ∀ readonly, TemplateWritable (writes := writes) readonly → ∀ suffix,
    ∃ afterReadonly, TemplateWritable (writes := writes) afterReadonly ∧
      ∀ out final, ResumePath layouts p suffix flow ⟨t,loans,afterReadonly⟩ out final →
        LoopTestPath layouts p e inv rank body (rest ++ suffix) previous ⟨c,loans,readonly⟩ out final

/-- Completion of a whole function or suffix, where a final tail expression is
not itself a statement prefix to which another source statement may be appended. -/
def TemplateCompletion {loans writes : List String} (layouts : List Layout) (p : S6.Surface.Program) (ss : List S6.Surface.Stmt)
    (c : Context) (flow : Flow) (t : Context) : Prop :=
  ∀ readonly, TemplateWritable (writes := writes) readonly → ∃ afterReadonly, TemplateWritable (writes := writes) afterReadonly ∧
    BodyPath layouts p ss ⟨c,loans,readonly⟩ flow ⟨t,loans,afterReadonly⟩

theorem TemplateReplay.prepend_completion (first : TemplateReplay (writes := writes) (loans := loans) layouts p pre c .normal middle)
    (last : TemplateCompletion (writes := writes) (loans := loans) layouts p suffix middle flow final) :
    TemplateCompletion (writes := writes) (loans := loans) layouts p (pre ++ suffix) c flow final := by
  intro readonly safe
  obtain ⟨middleReadonly,middleSafe,path⟩ := first readonly safe suffix
  obtain ⟨afterReadonly,afterSafe,lastPath⟩ := last middleReadonly middleSafe
  exact ⟨afterReadonly,afterSafe,by simpa only [List.append_nil] using path flow _ lastPath⟩

namespace LoopReplay

theorem stop (test : PureValue (loans := loans) layouts p c e (.bool false))
    (tail : TemplateReplay (writes := writes) (loans := loans) layouts p rest c flow final) :
    LoopReplay (writes := writes) (loans := loans) layouts p e inv rank body rest previous c flow final := by
  intro readonly safe suffix
  obtain ⟨afterReadonly,afterSafe,path⟩ := tail readonly safe suffix
  exact ⟨afterReadonly,afterSafe,fun out last resume => LoopTestPath.stop (test readonly) (path out last resume)⟩

theorem next (test : PureValue (loans := loans) layouts p c e (.bool true))
    (measure : PureValue (loans := loans) layouts p c rank value) (integer : value.asInt = .ok current)
    (valid : (current < 0 || previous.any (fun old => current >= old)) = false)
    (bodyRun : TemplateReplay (writes := writes) (loans := loans) layouts p body c mode middle)
    (back : mode = .normal ∨ mode = .continueLoop)
    (invariants : PureClauses (loans := loans) layouts p middle inv)
    (tail : LoopReplay (writes := writes) (loans := loans) layouts p e inv rank body rest (some current) middle flow final) :
    LoopReplay (writes := writes) (loans := loans) layouts p e inv rank body rest previous c flow final := by
  intro readonly safe suffix
  obtain ⟨bodyReadonly,bodySafe,bodyPath⟩ := bodyRun.to_path safe
  obtain ⟨afterReadonly,afterSafe,path⟩ := tail bodyReadonly bodySafe suffix
  refine ⟨afterReadonly,afterSafe,?_⟩
  intro out last resume
  exact LoopTestPath.next (test readonly) (measure readonly) integer valid bodyPath back
    (fun clause member => invariants clause member bodyReadonly) (path out last resume)

theorem return_ (test : PureValue (loans := loans) layouts p c e (.bool true))
    (measure : PureValue (loans := loans) layouts p c rank value) (integer : value.asInt = .ok current)
    (valid : (current < 0 || previous.any (fun old => current >= old)) = false)
    (bodyRun : TemplateReplay (writes := writes) (loans := loans) layouts p body c (.returned result) final) :
    LoopReplay (writes := writes) (loans := loans) layouts p e inv rank body rest previous c (.returned result) final := by
  intro readonly safe suffix
  obtain ⟨afterReadonly,afterSafe,bodyPath⟩ := bodyRun.to_path safe
  refine ⟨afterReadonly,afterSafe,?_⟩
  intro out last resume
  obtain ⟨rfl,rfl⟩ := resume
  exact LoopTestPath.return_ (test readonly) (measure readonly) integer valid bodyPath

end LoopReplay

namespace TemplateReplay

theorem annotatedLoop (invariants : PureClauses (loans := loans) layouts p c inv)
    (run : LoopReplay (writes := writes) (loans := loans) layouts p e inv rank body rest none c flow final) :
    TemplateReplay (writes := writes) (loans := loans) layouts p (.annotatedLoop e inv rank body :: rest) c flow final := by
  intro readonly safe suffix
  obtain ⟨afterReadonly,afterSafe,path⟩ := run readonly safe suffix
  refine ⟨afterReadonly,afterSafe,?_⟩
  intro out last resume
  exact BodyPath.annotatedLoop (fun clause member => invariants clause member readonly) (path out last resume)

end TemplateReplay
end S6.Pilot.ScopedReplay

namespace S6.Pilot.ScopedReplay
open Validator.Showcase.FragmentV1 S6.Surface
open S6.Pilot.ScopeTemplate (LoanFree)
variable {loans writes : List String} {layouts : List Layout} {p : S6.Surface.Program}

/-- A new mutable binding becomes writable only after its initializer runs.
The caller may have had a readonly binding with the same local name. -/
theorem TemplateReplay.bindingGrow (value : PureValue (loans := loans) layouts p c e v)
    (rest : TemplateReplay (writes := n :: writes) (loans := loans) layouts p ss (c.set n v) flow final) :
    TemplateReplay (writes := writes) (loans := loans) layouts p (.binding true n ty e :: ss) c flow final := by
  intro readonly safe suffix
  have permitted : TemplateWritable (writes := n :: writes) (readonly.filter (· != n)) := by
    intro name member present
    rcases List.mem_cons.mp member with equal | old
    · subst name; simpa using present
    · exact safe name old (List.mem_filter.mp present).1
  obtain ⟨afterReadonly,afterSafe,path⟩ := rest (readonly.filter (· != n)) permitted suffix
  exact ⟨afterReadonly,(fun name member => afterSafe name (by simp [member])),
    fun out last resume => BodyPath.binding (value readonly) (path out last resume)⟩

theorem TemplateReplay.letMutGrow (value : PureValue (loans := loans) layouts p c e v)
    (rest : TemplateReplay (writes := n :: writes) (loans := loans) layouts p ss (c.set n v) flow final) :
    TemplateReplay (writes := writes) (loans := loans) layouts p (.letMut n e :: ss) c flow final := by
  intro readonly safe suffix
  have permitted : TemplateWritable (writes := n :: writes) (readonly.filter (· != n)) := by
    intro name member present
    rcases List.mem_cons.mp member with equal | old
    · subst name; simpa using present
    · exact safe name old (List.mem_filter.mp present).1
  obtain ⟨afterReadonly,afterSafe,path⟩ := rest (readonly.filter (· != n)) permitted suffix
  exact ⟨afterReadonly,(fun name member => afterSafe name (by simp [member])),
    fun out last resume => BodyPath.letMut (value readonly) (path out last resume)⟩

theorem TemplateReplay.breakLoop :
    TemplateReplay (writes := writes) (loans := loans) layouts p (.breakLoop :: ss) c .breakLoop c := by
  intro readonly safe suffix
  refine ⟨readonly,safe,?_⟩
  intro out final resume
  obtain ⟨rfl,rfl⟩ := resume
  intro stack
  exact .next rfl .refl

theorem TemplateReplay.setLocal [LoanFree loans name]
    (value : PureValue (loans := loans) layouts p c e v)
    (rest : TemplateReplay (writes := writes) (loans := loans) layouts p ss (c.set name v) flow final)
    (root : name ∈ writes := by decide) :
    TemplateReplay (writes := writes) (loans := loans) layouts p (.set (.local name) e :: ss) c flow final := by
  intro readonly safe suffix
  obtain ⟨afterReadonly,afterSafe,path⟩ := rest readonly safe suffix
  exact ⟨afterReadonly,afterSafe,fun out last resume =>
    BodyPath.setLocal (writable_allowed safe root) (value readonly) (path out last resume)⟩

#print axioms TemplateReplay.bindingGrow
#print axioms TemplateReplay.letMutGrow
#print axioms TemplateReplay.breakLoop
#print axioms TemplateReplay.setLocal
end S6.Pilot.ScopedReplay

namespace S6.Pilot.ScopedReplay
open Validator.Showcase.FragmentV1 S6.Surface
variable {loans writes : List String} {layouts : List Layout} {p : S6.Surface.Program}

theorem LoopReplay.break_ (test : PureValue (loans := loans) layouts p c e (.bool true))
    (measure : PureValue (loans := loans) layouts p c rank value) (integer : value.asInt = .ok current)
    (valid : (current < 0 || previous.any (fun old => current >= old)) = false)
    (bodyRun : TemplateReplay (writes := writes) (loans := loans) layouts p body c .breakLoop middle)
    (invariants : PureClauses (loans := loans) layouts p middle inv)
    (tail : TemplateReplay (writes := writes) (loans := loans) layouts p rest middle flow final) :
    LoopReplay (writes := writes) (loans := loans) layouts p e inv rank body rest previous c flow final := by
  intro readonly safe suffix
  obtain ⟨bodyReadonly,bodySafe,bodyPath⟩ := bodyRun.to_path safe
  obtain ⟨afterReadonly,afterSafe,path⟩ := tail bodyReadonly bodySafe suffix
  exact ⟨afterReadonly,afterSafe,fun out last resume => LoopTestPath.break_ (test readonly) (measure readonly)
    integer valid bodyPath (fun clause member => invariants clause member bodyReadonly) (path out last resume)⟩

#print axioms LoopReplay.break_
end S6.Pilot.ScopedReplay
