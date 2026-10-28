import S6.ScanLine.Local

/-!
[inferred] Actual scope updates for all scan arms; inherited loans are retained.
-- @ref LLP 0002.003.001#8-the-s6-pilot — source-local bookkeeping shared by the arms.
-/
namespace S6.ScanLine
open Validator.Showcase.FragmentV1 S6.Surface
variable {s : Scope}

def put (s : Scope) (name : String) (value : Val) : Scope :=
  {s with context := s.context.set name value}

def bind (s : Scope) (name : String) (mutable_ : Bool) (value : Val) : Scope :=
  {s with context := s.context.set name value, readonly := if mutable_ then s.readonly.filter (· != name) else name :: s.readonly.filter (· != name)}

@[simp] theorem put_loans : (put s name value).loans = s.loans := rfl
@[simp] theorem put_readonly : (put s name value).readonly = s.readonly := rfl
@[simp] theorem bind_loans : (bind s name mutable_ value).loans = s.loans := rfl
@[simp] theorem put_heap : (put s name value).context.heap = s.context.heap := rfl
@[simp] theorem bind_heap : (bind s name mutable_ value).context.heap = s.context.heap := rfl

theorem read_put_scalar (available : s.loans.contains name = false) :
    machineRead (put s name (.scalar kind raw)).context (put s name (.scalar kind raw)).loans name = .ok (.scalar kind raw) := by
  simp only [put,machineRead,available,Bool.false_eq_true,↓reduceIte,read_set_scalar,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem read_bind_scalar (available : s.loans.contains name = false) :
    machineRead (bind s name mutable_ (.scalar kind raw)).context (bind s name mutable_ (.scalar kind raw)).loans name = .ok (.scalar kind raw) := by
  simp only [bind,machineRead,available,Bool.false_eq_true,↓reduceIte,read_set_scalar,Bind.bind,Except.bind,Pure.pure,Except.pure]

@[simp] theorem context_read_set_bool (c : Surface.Context) (name : String) (b : Bool) :
    (c.set name (.bool b)).read name = .ok (.bool b) := by
  simp [Surface.Context.set,Surface.Context.read,List.find?,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem read_put_bool (available : s.loans.contains name = false) :
    machineRead (put s name (.bool b)).context (put s name (.bool b)).loans name = .ok (.bool b) := by
  simp only [put,machineRead,available,Bool.false_eq_true,↓reduceIte,context_read_set_bool,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem read_bind_bool (available : s.loans.contains name = false) :
    machineRead (bind s name mutable_ (.bool b)).context (bind s name mutable_ (.bool b)).loans name = .ok (.bool b) := by
  simp only [bind,machineRead,available,Bool.false_eq_true,↓reduceIte,context_read_set_bool,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem read_put_other (different : other ≠ name) :
    machineRead (put s name value).context (put s name value).loans other =
      machineRead s.context s.loans other := by
  simp only [put,machineRead,read_set_other _ _ _ _ different]

theorem read_bind_other (different : other ≠ name) :
    machineRead (bind s name mutable_ value).context (bind s name mutable_ value).loans other =
      machineRead s.context s.loans other := by
  simp only [bind,machineRead,read_set_other _ _ _ _ different]

theorem buffer_put_other (different : other ≠ name) :
    (put s name value).context.buffer other = s.context.buffer other := by
  simp only [put,Surface.Context.buffer,read_set_other _ _ _ _ different]

theorem buffer_bind_other (different : other ≠ name) :
    (bind s name mutable_ value).context.buffer other = s.context.buffer other := by
  simp only [bind,Surface.Context.buffer,read_set_other _ _ _ _ different]

theorem writable_bind_other
    (allowed : (s.readonly.contains other || s.loans.contains other) = false)
    (different : other ≠ name) :
    ((bind s name mutable_ value).readonly.contains other || (bind s name mutable_ value).loans.contains other) = false := by
  have clean : other ∉ s.readonly ∧ other ∉ s.loans := by simpa using allowed
  have filtered : other ∉ s.readonly.filter (· != name) := fun h => clean.1 (List.mem_filter.mp h).1
  cases mutable_ <;> simpa [bind,Ne.symm different,different] using clean

theorem writable_bind_mutable (available : s.loans.contains name = false) :
    ((bind s name true value).readonly.contains name || (bind s name true value).loans.contains name) = false := by
  have clean : name ∉ s.loans := by simpa using available
  simp [bind,clean]

/-- Permissions needed after token routing, carried through nested scans. -/
structure CallerPermissions (s : Scope) : Prop where
  state : (s.readonly.contains "s" || s.loans.contains "s") = false
  column : (s.readonly.contains "bad_col" || s.loans.contains "bad_col") = false
  kind : (s.readonly.contains "kind" || s.loans.contains "kind") = false

theorem CallerPermissions.put (permissions : CallerPermissions s) :
    CallerPermissions (put s name value) := ⟨permissions.state,permissions.column,permissions.kind⟩

theorem CallerPermissions.bind (permissions : CallerPermissions s)
    (state : "s" ≠ name) (column : "bad_col" ≠ name) (kind : "kind" ≠ name) :
    CallerPermissions (bind s name mutable_ value) :=
  ⟨writable_bind_other permissions.state state,writable_bind_other permissions.column column,
    writable_bind_other permissions.kind kind⟩

end S6.ScanLine
