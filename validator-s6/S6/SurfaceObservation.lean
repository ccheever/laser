import S6.SurfacePaths
import S6.SurfaceProgram

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — complete returns, inouts and traps at each function boundary.
namespace S6.Surface
open Validator.Showcase.FragmentV1

/-- Traps stop before consuming the caller's continuation. Calls then unwind by
machineStep, which copies out scalar/record roots even on this path. -/
def TrapPath (layouts : List Layout) (p : Program) (ss : List Stmt)
    (s : Scope) (code : String) (t : Scope) : Prop :=
  ∀ stack, MachineSteps layouts p (s.machine (.statements ss) stack)
    (t.machine (.failed (.trap code)) stack)

theorem TrapPath.exec (path : TrapPath layouts p ss s code t) :
    Exec layouts p (s.machine (.statements ss) []) (t.machine (.failed (.trap code)) []) :=
  ⟨path [],rfl⟩

def scalarValue : Val → EvalM Value
  | .scalar _ v => .ok v | .bool b => .ok (.bool b)
  | _ => .error (.invalid "expected scalar inout")

/-- Frozen scalarization keeps the source root before @ and its field after . .
The captured ENTRY frame is used even if an IR trap is inside a nested call. -/
def scalarizedValue (source : Context) (name : String) : EvalM Value := do
  let root := ((name.splitOn "@").head?).getD name
  let parts := name.splitOn "."
  let value ← source.read root
  let value ← if parts.length > 1 then getField value parts.getLast! else pure value
  scalarValue value

/-- Every scalarized inout parameter is compared, with no optional conjunct.
For scan_line this quantifies all eight State cells AND bad_col. -/
def InoutsAgree (fn : Validator.Showcase.FragmentV1.Function) (entryFrame : Frame)
    (ir : State) (source : Context) : Prop :=
  ∀ param ∈ fn.params, ∀ names, param = .inout names → ∀ name ∈ names,
    ∃ value, scalarizedValue source name = .ok value ∧ entryFrame.read ir name = .ok value

/-- The all-address equality includes every passed buffer, every record field,
every unused byte and padding byte, and every initialized bit. -/
def SharedStateAgree (fn : Validator.Showcase.FragmentV1.Function) (entryFrame : Frame)
    (ir : State) (source : Context) : Prop :=
  ir.mem = source.heap.mem ∧ ir.initialized = source.heap.initialized ∧
  InoutsAgree fn entryFrame ir source

/-- Returns preserve declaration order. Option<size> has tag then payload; the
none payload is zero in the frozen representation. -/
def returnValues : Val → EvalM (List Value)
  | .unit => .ok []
  | .optionSize none => .ok [.bool false,.bits .w64 0]
  | .optionSize (some n) => .ok [.bool true,.bits .w64 n]
  | .record fields => fields.mapM (fun (_,v) => scalarValue v)
  | v => do pure [← scalarValue v]

end S6.Surface
