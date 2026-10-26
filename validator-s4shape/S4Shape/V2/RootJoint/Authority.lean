import S4Shape.Callee.SourceAccess
import S4Shape.V2.RootMemory.CellProtection

/-!+[inferred] The interpreter already checks initialization and descriptor bounds.
Authority connects those descriptors to public entry regions. This recovers
safety on the very same byte-replay prefix, rather than replaying it twice.
-- @ref LLP 0002.003#118-s4-the-route — decision 11: retain protection in one root simulation.
-/
namespace S4Shape.V2.RootJoint.Authority
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
open S4Shape.Callee (BufferAuthority)
set_option maxHeartbeats 2000000
set_option maxRecDepth 32768
set_option backward.isDefEq.respectTransparency false

def names : List Name := ["b","toks","refs","levels","saved","$threshold"]

def Named (p : Program) (a : EntryInput) (frame : Frame) : Prop :=
  ∀ b ∈ frame.buffers, b.name ∈ names → BufferAuthority p a b

def All (p : Program) (a : EntryInput) (frame : Frame) : Prop :=
  ∀ b ∈ frame.buffers, BufferAuthority p a b

theorem all_named (all : All p a frame) : Named p a frame :=
  fun b member _ => all b member

theorem lookup (authority : Named p a frame) (named : name ∈ names)
    (found : frame.buffer name = .ok b) : BufferAuthority p a b := by
  apply authority b (Hoare.CoreRules.buffer_member found)
  rw [Hoare.CoreRules.buffer_name found]
  exact named

theorem forward (authority : BufferAuthority p a b)
    (mode : writable = true → b.writable = true) :
    BufferAuthority p a {b with name, writable} := by
  intro layout selected
  obtain ⟨r,member,named,role,base,bytes,allowed,nowrap⟩ := authority layout selected
  exact ⟨r,member,named,role,base,bytes,fun h => allowed (mode h),nowrap⟩

def argSafe : CallArg → Bool
  | .buffer name => names.contains name
  | _ => true

def stmtSafe : Stmt → Bool
  | .load _ name _ _ _ | .store name _ _ _ _ | .checkAccess name _ _ _ _
    | .loadLane _ name _ _ | .storeLane name _ _ _ => names.contains name
  | .call _ _ args _ => args.all argSafe
  | .seq left right => stmtSafe left && stmtSafe right
  | .ite prep _ yes no => stmtSafe prep && stmtSafe yes && stmtSafe no
  | .while prep _ _ body => stmtSafe prep && stmtSafe body
  | _ => true

def TaskSafe : Task → Prop
  | .stmt statement => stmtSafe statement = true
  | .branch _ yes no => stmtSafe yes = true ∧ stmtSafe no = true
  | .loopHead prep _ _ body _ | .loopTest prep _ _ body _ | .loopNext prep _ _ body _ =>
    stmtSafe prep = true ∧ stmtSafe body = true
  | .loopBreak _ => True

def TodoSafe (tasks : List Task) : Prop := ∀ task ∈ tasks, TaskSafe task

def Invariant (p : Program) (a : EntryInput) (c : Config) : Prop :=
  Named p a c.frame ∧ TodoSafe c.todo ∧
    ∀ caller ∈ c.callers, Named p a caller.frame ∧ TodoSafe caller.rest

def BodiesSafe (p : Program) : Prop :=
  ∀ callee fn, p.function callee = .ok fn → stmtSafe fn.body = true

theorem argument (h : prepareArg caller before param arg = .ok after)
    (callerAuthority : Named p a caller) (safe : argSafe arg = true)
    (calleeAuthority : All p a before.callee) : All p a after.callee := by
  cases Frames.argumentTransfer caller before after param arg h with
  | value => exact calleeAuthority
  | inout => exact calleeAuthority
  | buffer spec actual buffer source layout writable unreserved unshared unsupplied =>
    intro b member
    rcases List.mem_append.mp member with old | added
    · exact calleeAuthority b old
    · have same := List.mem_singleton.mp added
      subst b
      exact forward (lookup callerAuthority (by simpa [argSafe] using safe) source) writable

theorem arguments (h : prepareArgs caller before params args = .ok after)
    (callerAuthority : Named p a caller) (safe : args.all argSafe = true)
    (calleeAuthority : All p a before.callee) : All p a after.callee := by
  induction params generalizing before args with
  | nil =>
    cases args with
    | nil => cases h; exact calleeAuthority
    | cons _ _ => simp [prepareArgs] at h
  | cons param params ih =>
    cases args with
    | nil => simp [prepareArgs] at h
    | cons arg args =>
      obtain ⟨head,tail⟩ := Bool.and_eq_true_iff.mp safe
      cases first : prepareArg caller before param arg with
      | error message => simp [prepareArgs,first,Bind.bind,Except.bind] at h
      | ok middle =>
        have last : prepareArgs caller middle params args = .ok after := by
          simpa [prepareArgs,first,Bind.bind,Except.bind] using h
        exact ih last tail (argument first callerAuthority head calleeAuthority)

theorem call (bodies : BodiesSafe p) (h : prepareCall p c dst callee args = .ok t)
    (inv : Invariant p a c) (safe : args.all argSafe = true) : Invariant p a t := by
  obtain ⟨fn,frame,state,prepared,lookup,allocated,args,rfl⟩ := Frames.prepareCall_effect p c t dst callee args h
  obtain ⟨_,_,buffers,_⟩ := Frames.allocateFrame_effect fn c.state frame state allocated
  have empty : All p a frame := by intro b member; rw [buffers] at member; cases member
  have preparedAuthority := arguments args inv.1 safe empty
  refine ⟨?_,?_,?_⟩
  · intro b member named
    rcases List.mem_append.mp member with supplied | pool
    · exact preparedAuthority b supplied
    · have original := (List.mem_filter.mp pool).1
      exact inv.1 b original named
  · intro task member
    have same := List.mem_singleton.mp member
    subst task
    exact bodies callee fn lookup
  · intro caller member
    rcases List.mem_cons.mp member with rfl | older
    · exact ⟨inv.1,inv.2.1⟩
    · exact inv.2.2 caller older

end S4Shape.V2.RootJoint.Authority
