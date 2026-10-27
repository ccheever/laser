import S6.SurfaceExact

-- @ref LLP 0002.003#4-sequence-gates-and-cost — compositional paths preserve every permission and continuation.
namespace S6.Surface
open Validator.Showcase.FragmentV1

structure Scope where
  context : Context
  loans : List String := []
  readonly : List String := []

def Scope.machine (s : Scope) (control : Control) (stack : List Kont) : Machine :=
  ⟨control,s.context,stack,s.loans,s.readonly⟩

def ExprPath (layouts : List Layout) (p : Program) (e : Expr) (s : Scope) (v : Val) (t : Scope) : Prop :=
  ∀ stack, MachineSteps layouts p (s.machine (.expression e) stack) (t.machine (.value v) stack)

def BodyPath (layouts : List Layout) (p : Program) (ss : List Stmt) (s : Scope) (flow : Flow) (t : Scope) : Prop :=
  ∀ stack, MachineSteps layouts p (s.machine (.statements ss) stack) (t.machine (.flow flow) stack)

theorem path_trans (first : MachineSteps layouts p a b) (last : MachineSteps layouts p b c) :
    MachineSteps layouts p a c := by
  induction first with
  | refl => exact last
  | next step _ ih => exact .next step (ih last)

theorem BodyPath.exec (path : BodyPath layouts p ss s flow t) :
    Exec layouts p (s.machine (.statements ss) []) (t.machine (.flow flow) []) :=
  ⟨path [],rfl⟩

namespace ExprPath

variable {s t u : Scope}

theorem var (read : machineRead s.context s.loans n = .ok v) : ExprPath layouts p (.var n) s v s := by
  intro stack
  exact .next (by simp [machineStep,Scope.machine,Machine.accept,Machine.next,read]) .refl

theorem num (bound : n ≤ k.max) : ExprPath layouts p (.num k n) s (Val.nat k n) s := by
  intro stack
  exact .next (by simp [machineStep,Scope.machine,Machine.accept,Machine.next,bound]) .refl

theorem boolean : ExprPath layouts p (.boolean b) s (.bool b) s := by
  intro stack
  exact .next rfl .refl

theorem field (read : (do getField (← machineRead s.context s.loans r) f) = .ok v) :
    ExprPath layouts p (.field r f) s v s := by
  intro stack
  have step : machineStep layouts p (s.machine (.expression (.field r f)) stack) =
      s.machine (.value v) stack := by
    simp [machineStep,Scope.machine,Machine.accept,Machine.next,read]
  exact .next step .refl

theorem group (value : ExprPath layouts p e s v t) : ExprPath layouts p (.group e) s v t := by
  intro stack
  exact .next rfl (value stack)

theorem unary (value : ExprPath layouts p e s v t) (apply_ : applyUnary op v = .ok result)
    (step : ∀ stack, machineStep layouts p (s.machine (.expression expr) stack) =
      s.machine (.expression e) (.unary op :: stack)) : ExprPath layouts p expr s result t := by
  intro stack
  exact .next (step stack) (path_trans (value (.unary op :: stack))
    (.next (by simp [machineStep,Scope.machine,Machine.accept,Machine.next,apply_]) .refl))

theorem binary (left : ExprPath layouts p lhs s x t) (right : ExprPath layouts p rhs t y u)
    (opAnd : (op == .andThen) = false) (opOr : (op == .orElse) = false)
    (apply_ : checkedBinary op x y = .ok result) :
    ExprPath layouts p (.binary op lhs rhs) s result u := by
  intro stack
  refine .next rfl (path_trans (left (.binaryLeft op rhs :: stack)) ?_)
  exact .next (by simp [machineStep,Scope.machine,Machine.push,opAnd,opOr])
    (path_trans (right (.binaryRight op x :: stack))
      (.next (by simp [machineStep,Scope.machine,Machine.accept,Machine.next,opAnd,opOr,apply_]) .refl))

theorem shortStop (left : ExprPath layouts p lhs s (.bool b) t)
    (op_ : op = .andThen ∨ op = .orElse)
    (skip : ((op == .andThen && !b) || (op == .orElse && b)) = true) :
    ExprPath layouts p (.binary op lhs rhs) s (.bool b) t := by
  intro stack
  refine .next rfl (path_trans (left (.binaryLeft op rhs :: stack)) ?_)
  rcases op_ with rfl | rfl <;> cases b <;>
    exact .next (by simp_all [machineStep,Scope.machine,Machine.next,Val.asBool]) .refl

theorem shortNext (left : ExprPath layouts p lhs s (.bool b) t)
    (right : ExprPath layouts p rhs t (.bool result) u)
    (op_ : op = .andThen ∨ op = .orElse)
    (skip : ((op == .andThen && !b) || (op == .orElse && b)) = false) :
    ExprPath layouts p (.binary op lhs rhs) s (.bool result) u := by
  intro stack
  refine .next rfl (path_trans (left (.binaryLeft op rhs :: stack)) ?_)
  rcases op_ with rfl | rfl
  · have hb : b = true := by
      cases b <;> simp_all only [show (Op.andThen == .andThen) = true from rfl,
        show (Op.andThen == .orElse) = false from rfl,Bool.true_and,Bool.false_and,
        Bool.false_or,Bool.or_false,Bool.not_false,Bool.not_true,Bool.false_eq_true]
    subst b
    exact .next rfl (path_trans (right (.binaryRight .andThen (.bool true) :: stack)) (.next rfl .refl))
  · have hb : b = false := by simpa only [show (Op.orElse == .andThen) = false from rfl,
      show (Op.orElse == .orElse) = true from rfl,Bool.true_and,Bool.false_and,Bool.false_or] using skip
    subst b
    exact .next rfl (path_trans (right (.binaryRight .orElse (.bool false) :: stack)) (.next rfl .refl))

theorem index (index : ExprPath layouts p i s v t) (nat : v.asNat = .ok n)
    (read : readField layouts t.context b n f = .ok result) :
    ExprPath layouts p (.element b i f) s result t := by
  intro stack
  exact .next rfl (path_trans (index (.index b (some f) false :: stack))
    (.next (by simp [machineStep,Scope.machine,Machine.accept,Machine.next,nat,lift,read,
      Except.mapError,Bind.bind,Except.bind]) .refl))

end ExprPath

namespace BodyPath

theorem nil : BodyPath layouts p [] s .normal s := by
  intro stack
  exact .next rfl .refl

theorem result (value : ExprPath layouts p e s v t) : BodyPath layouts p [.result e] s (.returned v) t := by
  intro stack
  exact .next rfl (path_trans (value (.returnValue :: stack)) (.next rfl .refl))

theorem earlyReturn (value : ExprPath layouts p e s v t) : BodyPath layouts p (.earlyReturn e :: rest) s (.returned v) t := by
  intro stack
  exact .next rfl (path_trans (value (.returnValue :: stack)) (.next rfl .refl))

theorem letMut (value : ExprPath layouts p e s v t)
    (rest : BodyPath layouts p ss
      {t with context := t.context.set n v,readonly := t.readonly.filter (· != n)} flow final) :
    BodyPath layouts p (.letMut n e :: ss) s flow final := by
  intro stack
  exact .next rfl (path_trans (value (.binding n true ss :: stack)) (.next rfl (rest stack)))

theorem binding (value : ExprPath layouts p e s v t)
    (rest : BodyPath layouts p ss {t with context := t.context.set n v, readonly := if mutable_ then t.readonly.filter (· != n) else n :: t.readonly.filter (· != n)} flow final) :
    BodyPath layouts p (.binding mutable_ n ty e :: ss) s flow final := by
  intro stack
  exact .next rfl (path_trans (value (.binding n mutable_ ss :: stack)) (.next rfl (rest stack)))

theorem branch (test : ExprPath layouts p e s (.bool b) t)
    (rest : BodyPath layouts p ((if b then yes else no) ++ ss) t flow final) :
    BodyPath layouts p (.branch e yes no :: ss) s flow final := by
  intro stack
  exact .next rfl (path_trans (test (.branch yes no ss :: stack)) (.next rfl (rest stack)))

theorem setLocal (allowed : (s.readonly.contains n || s.loans.contains n) = false)
    (value : ExprPath layouts p e s v t)
    (rest : BodyPath layouts p ss {t with context := t.context.set n v} flow final) :
    BodyPath layouts p (.set (.local n) e :: ss) s flow final := by
  intro stack
  have clean : ¬(n ∈ s.readonly ∨ n ∈ s.loans) := by simpa using allowed
  have step : machineStep layouts p (s.machine (.statements (.set (.local n) e :: ss)) stack) =
      s.machine (.expression e) (.assignment (.local n) none .unit ss :: stack) := by
    simp [machineStep,Scope.machine,Machine.push,prepareAssignment,clean]
  refine .next step ?_
  exact path_trans (value (.assignment (.local n) none .unit ss :: stack))
    (.next rfl (rest stack))

theorem setElement (index : ExprPath layouts p i s iv t) (integer : iv.asNat = .ok n)
    (target : address layouts t.context b n f true = .ok (buf,fld,addr))
    (rhs : ExprPath layouts p e t v u) (write : (Target.memory buf fld addr).write u.context v = .ok after_)
    (rest : BodyPath layouts p ss {u with context := after_} flow final) :
    BodyPath layouts p (.set (.element b i f) e :: ss) s flow final := by
  intro stack
  refine .next rfl (path_trans (index (.placeIndex b f none e ss :: stack)) ?_)
  have prepared : machineStep layouts p (t.machine (.value iv) (.placeIndex b f none e ss :: stack)) =
      t.machine (.expression e) (.assignment (.memory buf fld addr) none .unit ss :: stack) := by
    simp [machineStep,Scope.machine,integer,lift,Except.mapError,Bind.bind,Except.bind,target,
      prepareAssignment,Machine.push,Pure.pure,Except.pure]
    rfl
  exact .next prepared (path_trans (rhs (.assignment (.memory buf fld addr) none .unit ss :: stack))
    (.next (by simp [machineStep,Scope.machine,write,Bind.bind,Except.bind]) (rest stack)))

theorem setField (allowed : (s.readonly.contains r || s.loans.contains r) = false)
    (target : (do getField (← machineRead s.context s.loans r) f) = .ok old)
    (rhs : ExprPath layouts p e s v t) (write : (Target.field r f).write t.context v = .ok after_)
    (rest : BodyPath layouts p ss {t with context := after_} flow final) :
    BodyPath layouts p (.set (.field r f) e :: ss) s flow final := by
  intro stack
  have clean : ¬(r ∈ s.readonly ∨ r ∈ s.loans) := by simpa using allowed
  have prepared : machineStep layouts p (s.machine (.statements (.set (.field r f) e :: ss)) stack) =
      s.machine (.expression e) (.assignment (.field r f) none .unit ss :: stack) := by
    simp [machineStep,Scope.machine,clean,target,prepareAssignment,Machine.push,Pure.pure,Except.pure]
    rfl
  exact .next prepared (path_trans (rhs (.assignment (.field r f) none .unit ss :: stack))
    (.next (by simp [machineStep,Scope.machine,write,Bind.bind,Except.bind]) (rest stack)))

theorem addLocal (allowed : (s.readonly.contains n || s.loans.contains n) = false)
    (read : s.context.read n = .ok x) (rhs : ExprPath layouts p e s y t)
    (sum : checkedBinary .add x y = .ok v)
    (rest : BodyPath layouts p ss {t with context := t.context.set n v} flow final) :
    BodyPath layouts p (.addAssign (.local n) e :: ss) s flow final := by
  intro stack
  have clean : ¬(n ∈ s.readonly ∨ n ∈ s.loans) := by simpa using allowed
  have prepared : machineStep layouts p (s.machine (.statements (.addAssign (.local n) e :: ss)) stack) =
      s.machine (.expression e) (.assignment (.local n) (some .add) x ss :: stack) := by
    simp [machineStep,Scope.machine,clean,prepareAssignment,Target.read,read,Machine.push]
  exact .next prepared (path_trans (rhs (.assignment (.local n) (some .add) x ss :: stack))
    (.next (by simp [machineStep,Scope.machine,sum,Target.write,Bind.bind,Except.bind,Pure.pure,Except.pure,Id.run]) (rest stack)))

theorem addField (allowed : (s.readonly.contains r || s.loans.contains r) = false)
    (target : (do getField (← machineRead s.context s.loans r) f) = .ok x)
    (read : (Target.field r f).read s.context = .ok x) (rhs : ExprPath layouts p e s y t)
    (sum : checkedBinary .add x y = .ok v) (write : (Target.field r f).write t.context v = .ok after_)
    (rest : BodyPath layouts p ss {t with context := after_} flow final) :
    BodyPath layouts p (.addAssign (.field r f) e :: ss) s flow final := by
  intro stack
  have clean : ¬(r ∈ s.readonly ∨ r ∈ s.loans) := by simpa using allowed
  have prepared : machineStep layouts p (s.machine (.statements (.addAssign (.field r f) e :: ss)) stack) =
      s.machine (.expression e) (.assignment (.field r f) (some .add) x ss :: stack) := by
    simp [machineStep,Scope.machine,clean,target,prepareAssignment,read,Machine.push]
  exact .next prepared (path_trans (rhs (.assignment (.field r f) (some .add) x ss :: stack))
    (.next (by simp [machineStep,Scope.machine,sum,write,Bind.bind,Except.bind]) (rest stack)))

theorem invoke (call : ExprPath layouts p (.call name args) s .unit t)
    (rest : BodyPath layouts p ss t flow final) :
    BodyPath layouts p (.invoke name args :: ss) s flow final := by
  intro stack
  exact .next rfl (path_trans (call (.discard ss :: stack)) (.next rfl (rest stack)))

theorem elseIf (test : ExprPath layouts p e s (.bool b) t)
    (rest : BodyPath layouts p ((if b then yes else [next]) ++ ss) t flow final) :
    BodyPath layouts p (.elseIf e yes next :: ss) s flow final := by
  intro stack
  exact .next rfl (path_trans (test (.branch yes [next] ss :: stack)) (.next rfl (rest stack)))

theorem continueLoop : BodyPath layouts p (.continueLoop :: ss) s .continueLoop s := by
  intro stack
  exact .next rfl .refl

theorem breakLoop : BodyPath layouts p (.breakLoop :: ss) s .breakLoop s := by
  intro stack
  exact .next rfl .refl

theorem subLocal (allowed : (s.readonly.contains n || s.loans.contains n) = false)
    (read : s.context.read n = .ok x) (rhs : ExprPath layouts p e s y t)
    (difference : checkedBinary .sub x y = .ok v)
    (rest : BodyPath layouts p ss {t with context := t.context.set n v} flow final) :
    BodyPath layouts p (.subAssign (.local n) e :: ss) s flow final := by
  intro stack
  have clean : ¬(n ∈ s.readonly ∨ n ∈ s.loans) := by simpa using allowed
  have prepared : machineStep layouts p (s.machine (.statements (.subAssign (.local n) e :: ss)) stack) =
      s.machine (.expression e) (.assignment (.local n) (some .sub) x ss :: stack) := by
    simp [machineStep,Scope.machine,clean,prepareAssignment,Target.read,read,Machine.push]
  exact .next prepared (path_trans (rhs (.assignment (.local n) (some .sub) x ss :: stack))
    (.next (by simp [machineStep,Scope.machine,difference,Target.write,Bind.bind,Except.bind,Pure.pure,Except.pure,Id.run]) (rest stack)))

end BodyPath
end S6.Surface
