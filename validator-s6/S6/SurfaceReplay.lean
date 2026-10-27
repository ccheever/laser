import S6.SurfaceScalarPaths
import S6.SurfaceLoopPaths

/-!
[inferred] A derived continuation-passing API for statement prefixes. It retains
the old replay proofs' Context-only bookkeeping while quantifying over every
actual readonly environment in which the template's two mutable locals may be
written. Every conclusion is a permission-carrying BodyPath; this is not an
alternative execution relation. Tail expressions are closed with BodyPath.result.
-- @ref LLP 0002.003#4-sequence-gates-and-cost — repair prefix composition without erasing permissions.
-/
namespace S6.Surface
open Validator.Showcase.FragmentV1
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

def PureValue (layouts : List Layout) (p : Program) (c : Context) (e : Expr) (v : Val) : Prop :=
  ∀ readonly, ExprPath layouts p e ⟨c,[],readonly⟩ v ⟨c,[],readonly⟩

def TemplateWritable (readonly : List String) : Prop := "i" ∉ readonly ∧ "frames" ∉ readonly

def ResumePath (layouts : List Layout) (p : Program) (suffix : List Stmt)
    (flow : Flow) (middle : Scope) (out : Flow) (final : Scope) : Prop :=
  match flow with
  | .normal => BodyPath layouts p suffix middle out final
  | _ => flow = out ∧ middle = final

def TemplateReplay (layouts : List Layout) (p : Program) (ss : List Stmt)
    (c : Context) (flow : Flow) (t : Context) : Prop :=
  ∀ readonly, TemplateWritable readonly → ∀ suffix,
    ∃ afterReadonly, TemplateWritable afterReadonly ∧
      ∀ out final, ResumePath layouts p suffix flow ⟨t,[],afterReadonly⟩ out final →
        BodyPath layouts p (ss ++ suffix) ⟨c,[],readonly⟩ out final

theorem writable_filter (safe : TemplateWritable readonly) : TemplateWritable (readonly.filter (· != n)) := by
  exact ⟨fun h => safe.1 (List.mem_filter.mp h).1,fun h => safe.2 (List.mem_filter.mp h).1⟩

theorem writable_aux (safe : TemplateWritable readonly) (i : n ≠ "i") (frames : n ≠ "frames") :
    TemplateWritable (n :: readonly.filter (· != n)) := by
  have filtered := writable_filter (n := n) safe
  constructor
  · simp only [List.mem_cons,not_or]
    exact ⟨Ne.symm i,filtered.1⟩
  · simp only [List.mem_cons,not_or]
    exact ⟨Ne.symm frames,filtered.2⟩

theorem writable_allowed (safe : TemplateWritable readonly) (root : n = "i" ∨ n = "frames") :
    (readonly.contains n || ([] : List String).contains n) = false := by
  rcases root with rfl | rfl
  · simpa using safe.1
  · simpa using safe.2

namespace PureValue

theorem trans (value : PureValue layouts p c e v) (same : (Except.ok v : EvalM Val) = .ok w) :
    PureValue layouts p c e w := by cases same; exact value

theorem var (read : c.read name = .ok v) : PureValue layouts p c (.var name) v := by
  intro readonly
  exact ExprPath.var (by simpa [machineRead] using read)

theorem num (bound : n ≤ k.max) : PureValue layouts p c (.num k n) (Val.nat k n) := by
  intro readonly
  exact ExprPath.num bound

theorem noneSize : PureValue layouts p c .noneSize (.optionSize none) := by
  intro readonly stack
  exact .next rfl .refl

theorem someSize (value : PureValue layouts p c arg (Val.nat .size n)) :
    PureValue layouts p c (.someSize arg) (.optionSize (some (BitVec.ofNat 64 n))) := by
  intro readonly
  exact ExprPath.unary (expr := .someSize arg) (op := .someSize) (value readonly) rfl (by intro stack; rfl)

theorem nat_binary [Unsigned k] (left : PureValue layouts p c lhs (Val.nat k x))
    (right : PureValue layouts p c rhs (Val.nat k y))
    (notAnd : (op == .andThen) = false) (notOr : (op == .orElse) = false)
    (operation : checkedBinary op (Val.nat k x) (Val.nat k y) = .ok result) :
    PureValue layouts p c (.binary op lhs rhs) result := by
  intro readonly
  exact ExprPath.binary (left readonly) (right readonly) notAnd notOr operation

end PureValue

namespace TemplateReplay

theorem to_path (run : TemplateReplay layouts p ss c flow t) (safe : TemplateWritable readonly) :
    ∃ afterReadonly, TemplateWritable afterReadonly ∧
      BodyPath layouts p ss ⟨c,[],readonly⟩ flow ⟨t,[],afterReadonly⟩ := by
  obtain ⟨afterReadonly,afterSafe,path⟩ := run readonly safe []
  refine ⟨afterReadonly,afterSafe,?_⟩
  cases flow with
  | normal => simpa using path _ _ BodyPath.nil
  | returned v => simpa using path _ _ ⟨rfl,rfl⟩
  | breakLoop => simpa using path _ _ ⟨rfl,rfl⟩
  | continueLoop => simpa using path _ _ ⟨rfl,rfl⟩

theorem nil : TemplateReplay layouts p [] c .normal c := by
  intro readonly safe suffix
  exact ⟨readonly,safe,fun _ _ path => path⟩

theorem letMut (value : PureValue layouts p c e v)
    (rest : TemplateReplay layouts p ss (c.set n v) flow final) :
    TemplateReplay layouts p (.letMut n e :: ss) c flow final := by
  intro readonly safe suffix
  obtain ⟨afterReadonly,afterSafe,path⟩ := rest (readonly.filter (· != n)) (writable_filter safe) suffix
  exact ⟨afterReadonly,afterSafe,fun out last resume => BodyPath.letMut (value readonly) (path out last resume)⟩

theorem binding (value : PureValue layouts p c e v)
    (rest : TemplateReplay layouts p ss (c.set n v) flow final)
    (fresh : mutable_ = true ∨ (n ≠ "i" ∧ n ≠ "frames") := by decide) :
    TemplateReplay layouts p (.binding mutable_ n ty e :: ss) c flow final := by
  intro readonly safe suffix
  let bound := if mutable_ then readonly.filter (· != n) else n :: readonly.filter (· != n)
  have permitted : TemplateWritable bound := by
    rcases fresh with rfl | ⟨i,frames⟩
    · exact writable_filter safe
    · cases mutable_ <;> first | exact writable_filter safe | exact writable_aux safe i frames
  obtain ⟨afterReadonly,afterSafe,path⟩ := rest bound permitted suffix
  exact ⟨afterReadonly,afterSafe,fun out last resume => BodyPath.binding (value readonly) (path out last resume)⟩

theorem branch (test : PureValue layouts p c e (.bool b))
    (body : TemplateReplay layouts p ((if b then yes else no) ++ ss) c flow final) :
    TemplateReplay layouts p (.branch e yes no :: ss) c flow final := by
  intro readonly safe suffix
  obtain ⟨afterReadonly,afterSafe,path⟩ := body readonly safe suffix
  refine ⟨afterReadonly,afterSafe,?_⟩
  intro out last resume
  apply BodyPath.branch (test readonly)
  simpa only [List.append_eq,List.append_assoc] using path out last resume

theorem elseIf (body : TemplateReplay layouts p (.branch e yes [next] :: ss) c flow final) :
    TemplateReplay layouts p (.elseIf e yes next :: ss) c flow final := by
  intro readonly safe suffix
  obtain ⟨afterReadonly,afterSafe,path⟩ := body readonly safe suffix
  refine ⟨afterReadonly,afterSafe,?_⟩
  intro out last resume stack
  have run := path out last resume stack
  cases run with
  | next step rest => exact .next step rest

theorem earlyReturn (value : PureValue layouts p c e v) :
    TemplateReplay layouts p (.earlyReturn e :: ss) c (.returned v) c := by
  intro readonly safe suffix
  refine ⟨readonly,safe,?_⟩
  intro out final resume
  obtain ⟨rfl,rfl⟩ := resume
  exact BodyPath.earlyReturn (value readonly)

theorem continueLoop : TemplateReplay layouts p (.continueLoop :: ss) c .continueLoop c := by
  intro readonly safe suffix
  refine ⟨readonly,safe,?_⟩
  intro out final resume
  obtain ⟨rfl,rfl⟩ := resume
  exact BodyPath.continueLoop

theorem append (first : TemplateReplay layouts p pre c .normal middle)
    (last : TemplateReplay layouts p suffix middle flow final) :
    TemplateReplay layouts p (pre ++ suffix) c flow final := by
  intro readonly safe tail
  obtain ⟨middleReadonly,middleSafe,firstPath⟩ := first readonly safe (suffix ++ tail)
  obtain ⟨afterReadonly,afterSafe,lastPath⟩ := last middleReadonly middleSafe tail
  refine ⟨afterReadonly,afterSafe,?_⟩
  intro out last resume
  simpa only [List.append_assoc] using firstPath out last (lastPath out last resume)

theorem invoke (call : ∀ readonly, TemplateWritable readonly →
      ExprPath layouts p (.call name args) ⟨c,[],readonly⟩ .unit ⟨middle,[],readonly⟩)
    (rest : TemplateReplay layouts p ss middle flow final) :
    TemplateReplay layouts p (.invoke name args :: ss) c flow final := by
  intro readonly safe suffix
  obtain ⟨afterReadonly,afterSafe,path⟩ := rest readonly safe suffix
  exact ⟨afterReadonly,afterSafe,fun out last resume => BodyPath.invoke (call readonly safe) (path out last resume)⟩

theorem addAssign (read : c.read name = .ok x) (value : PureValue layouts p c e y)
    (sum : checkedBinary .add x y = .ok v)
    (rest : TemplateReplay layouts p ss (c.set name v) flow final)
    (root : name = "i" ∨ name = "frames" := by decide) :
    TemplateReplay layouts p (.addAssign (.local name) e :: ss) c flow final := by
  intro readonly safe suffix
  obtain ⟨afterReadonly,afterSafe,path⟩ := rest readonly safe suffix
  exact ⟨afterReadonly,afterSafe,fun out last resume =>
    BodyPath.addLocal (writable_allowed safe root) read (value readonly) sum (path out last resume)⟩

theorem add_local [Unsigned k] (read : c.read name = .ok (Val.nat k x))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) (literal : y ≤ k.max) (bound : x+y ≤ k.max)
    (rest : TemplateReplay layouts p ss (c.set name (Val.nat k (x+y))) flow final)
    (root : name = "i" ∨ name = "frames" := by decide) :
    TemplateReplay layouts p (.addAssign (.local name) (.num k y) :: ss) c flow final := by
  intro readonly safe suffix
  obtain ⟨afterReadonly,afterSafe,path⟩ := rest readonly safe suffix
  refine ⟨afterReadonly,afterSafe,?_⟩
  intro out last resume
  apply BodyPath.addLocal (writable_allowed safe root) read (ExprPath.num literal)
    ((checked_nat k x y hx hy).trans (by simp [bound])) (path out last resume)

theorem sub_local [Unsigned k] (read : c.read name = .ok (Val.nat k x))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) (literal : y ≤ k.max) (bound : y ≤ x)
    (rest : TemplateReplay layouts p ss (c.set name (Val.nat k (x-y))) flow final)
    (root : name = "i" ∨ name = "frames" := by decide) :
    TemplateReplay layouts p (.subAssign (.local name) (.num k y) :: ss) c flow final := by
  intro readonly safe suffix
  obtain ⟨afterReadonly,afterSafe,path⟩ := rest readonly safe suffix
  refine ⟨afterReadonly,afterSafe,?_⟩
  intro out last resume
  apply BodyPath.subLocal (writable_allowed safe root) read (ExprPath.num literal)
    ((checked_nat k x y hx hy).trans (by simp [bound])) (path out last resume)

theorem store (integer : PureValue layouts p c indexExpr (Val.nat .size index))
    (small : index < 2^64)
    (target : address layouts c buffer index field true = .ok (descriptor,fld,addr))
    (value : PureValue layouts p c rhs (.scalar .u32 raw)) (typed : fld.ty.accepts raw = true)
    (rest : TemplateReplay layouts p ss
      {c with heap := ({c.heap with mem := raw.write c.heap.mem addr}).markInitialized addr fld.ty.bytes} flow final) :
    TemplateReplay layouts p (.set (.element buffer indexExpr field) rhs :: ss) c flow final := by
  intro readonly safe suffix
  obtain ⟨afterReadonly,afterSafe,path⟩ := rest readonly safe suffix
  refine ⟨afterReadonly,afterSafe,?_⟩
  intro out last resume
  apply BodyPath.setElement (integer readonly) (nat_value .size index small) target (value readonly)
    (by simp [Target.write,typed,Bind.bind,Except.bind,Pure.pure,Except.pure]) (path out last resume)

end TemplateReplay
end S6.Surface
