import S4Shape.V2.Boundary
import S4Shape.V2.FunctionSplit

-- @ref LLP 0002.003#118-s4-the-route — replay unchanged frozen transitions under the actual V2 program, with explicit call-context obligations.
namespace S4Shape.V2.ScanValues
open Validator Showcase.FragmentV1 Hoare
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

/-- Only the function fetched by the current transition is relevant. Returns,
loop administration, checks and scalar operations do not inspect the function
list. Memory operations use the separately equated layouts. -/
def HeadCallAgrees (p q : Program) (c : Config) : Prop :=
  match c.todo with
  | .stmt (.call _ name _ _) :: _ => p.function name = q.function name
  | _ => True

private theorem statement_agrees (p q : Program) (layouts : p.layouts = q.layouts)
    (c : Config) (stmt : Stmt)
    (calls : match stmt with | .call _ name _ _ => p.function name = q.function name | _ => True) :
    performStmt p c stmt = performStmt q c stmt := by
  cases stmt <;> try rfl
  all_goals simp only [performStmt,accessAddress,laneAddress,Program.layout,layouts]
  case call dst name args site => simp only [prepareCall,calls]

theorem step_program_agrees (p q : Program) (layouts : p.layouts = q.layouts)
    (c : Config) (calls : HeadCallAgrees p q c) : step p c = step q c := by
  unfold step
  congr 1
  unfold perform
  cases pending : c.todo with
  | nil => rfl
  | cons task rest =>
    cases task <;> try rfl
    case stmt stmt =>
      apply statement_agrees p q layouts
      cases stmt <;> simpa only [HeadCallAgrees,pending] using calls

/-- Call agreement is checked on every actual pre-state in the prefix. It is
not inferred merely from equality of an unchanged helper's constructor tree. -/
def CallsAgreeThrough (p q : Program) (n : Nat) (c : Config) : Prop :=
  ∀ k middle, k < n → Steps p k c middle → HeadCallAgrees p q middle

theorem steps_program_transport (p q : Program) (layouts : p.layouts = q.layouts)
    (path : Steps p n c t) (calls : CallsAgreeThrough p q n c) : Steps q n c t := by
  induction path with
  | refl c => exact .refl c
  | @cons c middle n t next rest ih =>
    have call := calls 0 c (by omega) (.refl c)
    have remaining : CallsAgreeThrough p q n middle := by
      intro k u bound prefix_
      exact calls (k+1) u (by omega) (.cons next prefix_)
    exact .cons ((step_program_agrees p q layouts c call).symm.trans next) (ih remaining)

theorem safe_transition_regions (p q : Program) (regions : entryRegions p a = entryRegions q a)
    (s t : State) : SafeTransition p a s t = SafeTransition q a s t := by
  simp only [SafeTransition,AccessAllowed,regions]

theorem path_safe_transport (p q : Program) (layouts : p.layouts = q.layouts)
    (regions : entryRegions p a = entryRegions q a)
    (path : Steps p n c t) (calls : CallsAgreeThrough p q n c)
    (safe : AccessSafe p a n c) : AccessSafe q a n c := by
  induction path with
  | refl c => trivial
  | @cons c middle n t next rest ih =>
    have call := calls 0 c (by omega) (.refl c)
    have nextV : step q c = .next middle :=
      (step_program_agrees p q layouts c call).symm.trans next
    have remaining : CallsAgreeThrough p q n middle := by
      intro k u bound prefix_
      exact calls (k+1) u (by omega) (.cons next prefix_)
    simp only [AccessSafe,next] at safe
    simp only [AccessSafe,nextV]
    exact ⟨(safe_transition_regions p q regions c.state middle.state) ▸ safe.1,ih remaining safe.2⟩

/-- Every local exit and the exact endpoint are retained. This covers ordinary
frozen helper paths once their fetched callees are discharged, including all
memory operations and loop checks; changed ident/emit calls remain explicit. -/
theorem segment_program_transport (p q : Program) (layouts : p.layouts = q.layouts)
    (segment : Segment p stmt c exit_ values t n)
    (calls : CallsAgreeThrough p q n {c with todo := .stmt stmt :: c.todo}) :
    Segment q stmt c exit_ values t n := by
  cases segment with
  | normal path rest scope => exact .normal (steps_program_transport p q layouts path calls) rest scope
  | returned path pending scope values => exact .returned (steps_program_transport p q layouts path calls) pending scope values
  | breakLoop path pending scope => exact .breakLoop (steps_program_transport p q layouts path calls) pending scope
  | continueLoop path pending scope => exact .continueLoop (steps_program_transport p q layouts path calls) pending scope

#print axioms step_program_agrees
#print axioms steps_program_transport
#print axioms path_safe_transport
#print axioms segment_program_transport
end S4Shape.V2.ScanValues
