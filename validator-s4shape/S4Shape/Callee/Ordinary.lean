import S4Shape.Callee.ControlSupport
import S4Shape.Callee.MemoryChecks
import S4Shape.Callee.ReplaySyntax

/-!
[inferred] Source-only certificates for ordinary steps. No constructor assumes
a target transition, target safety, a target execution or an InternalReplay.
The coverage/confinement obligation is named separately below; return-buffer
support alone does not supply it (Obstructions.lean).
-- @ref LLP 0002.003#118-s4-the-route — assemble unchanged ordinary replay from actual frozen facts.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open V2.ScanValues (DeclaredBuffer)

structure AccessReady (fn : Function) (a : EntryInput) (f : Frame) (s : State)
    (buffer : Name) (expr : Expr) (field : Name) (write : Bool) (check : Check)
    (b : Buffer) (fld : Field) (addr : Addr) : Prop where
  declared : DeclaredBuffer fn buffer
  used : buffer ∈ syntaxBuffers fn.body
  descriptor : f.buffer buffer = .ok b
  expression : ExprSupported fn expr
  address : accessAddress lexerS3 f s buffer expr field write = .ok (b,fld,addr,true)
  allowed : AccessAllowed lexerS3 a s ⟨b.region,b.role,write,addr,fld.ty.bytes,check.site⟩
  role : b.role ≠ .frames
  image : b.region ≠ "$image"

structure LaneReady (fn : Function) (a : EntryInput) (f : Frame) (s : State)
    (buffer : Name) (expr : Expr) (write : Bool) (check : Check) (b : Buffer) (addr : Addr) : Prop where
  declared : DeclaredBuffer fn buffer
  used : buffer ∈ syntaxBuffers fn.body
  descriptor : f.buffer buffer = .ok b
  expression : ExprSupported fn expr
  address : laneAddress lexerS3 f s buffer expr write = .ok (b,addr,true)
  allowed : AccessAllowed lexerS3 a s ⟨b.region,b.role,write,addr,16,check.site⟩
  role : b.role ≠ .frames
  image : b.region ≠ "$image"

inductive OrdinaryStep (fn : Function) (a : EntryInput) (footprint : Addr → Prop)
    (mutable : List Name) (f : Frame) (s : State) : List Task → State → List Task → Prop where
  | control (control : ControlStep fn f s before after_) : OrdinaryStep fn a footprint mutable f s before s after_
  | assign (expression : ExprSupported fn expr) (evaluated : eval f s expr = .ok value)
      (binding : f.binding name = .ok b) (typed : b.decl.ty.accepts value = true)
      (allowed : name ∈ fn.params.flatMap paramNames → name ∈ mutable) :
      OrdinaryStep fn a footprint mutable f s (.stmt (.assign name expr) :: rest) (s.setCell b.cell value) rest
  | load (access : AccessReady fn a f s buffer expr field false check b fld addr)
      (binding : f.binding name = .ok localBinding)
      (typed : localBinding.decl.ty.accepts (fld.ty.read s.mem addr) = true)
      (allowed : name ∈ fn.params.flatMap paramNames → name ∈ mutable) :
      OrdinaryStep fn a footprint mutable f s (.stmt (.load name buffer expr field check) :: rest)
        (recordAccess (s.setCell localBinding.cell (fld.ty.read s.mem addr)) b fld addr false check.site) rest
  | loadLane (access : LaneReady fn a f s buffer expr false check b addr)
      (binding : f.binding name = .ok localBinding)
      (typed : localBinding.decl.ty.accepts (.lane128 (s.mem.readLE addr 16)) = true)
      (allowed : name ∈ fn.params.flatMap paramNames → name ∈ mutable) :
      OrdinaryStep fn a footprint mutable f s (.stmt (.loadLane name buffer expr check) :: rest)
        (recordAccess (s.setCell localBinding.cell (.lane128 (s.mem.readLE addr 16)))
          b ⟨"$lane",0,.lane128⟩ addr false check.site) rest
  | store (access : AccessReady fn a f s buffer expr field true check b fld addr)
      (expression : ExprSupported fn valueExpr) (evaluated : eval f s valueExpr = .ok value)
      (typed : fld.ty.accepts value = true)
      (covered : ∀ j, j < fld.ty.bytes → footprint (addr + BitVec.ofNat 64 j)) :
      OrdinaryStep fn a footprint mutable f s (.stmt (.store buffer expr field valueExpr check) :: rest)
        (storedState s b fld addr value check.site) rest
  | storeLane (access : LaneReady fn a f s buffer expr true check b addr)
      (expression : ExprSupported fn valueExpr) (evaluated : eval f s valueExpr = .ok value)
      (typed : Ty.lane128.accepts value = true)
      (covered : ∀ j, j < 16 → footprint (addr + BitVec.ofNat 64 j)) :
      OrdinaryStep fn a footprint mutable f s (.stmt (.storeLane buffer expr valueExpr check) :: rest)
        (storedState s b ⟨"$lane",0,.lane128⟩ addr value check.site) rest
  | checkAccess (ready : AccessChecksReady fn a f s buffer expr fields write check.site)
      (nonempty : fields.isEmpty = false)
      (evaluated : fields.mapM (fun field => accessAddress lexerS3 f s buffer expr field write) = .ok addresses)
      (valid : addresses.all (fun (_,_,_,ok) => ok) = true) :
      OrdinaryStep fn a footprint mutable f s (.stmt (.checkAccess buffer expr fields write check) :: rest) s rest

theorem OrdinaryStep.supported
    (ready : OrdinaryStep fn a footprint mutable f s before sf active)
    (support : TasksSupported fn before) : TasksSupported fn active := by
  cases ready with
  | control control => exact control.supported support
  | _ => exact (tasksSupported_cons support).2

theorem OrdinaryStep.actual
    (ready : OrdinaryStep fn a footprint mutable c.frame c.state before sf active)
    (todo : c.todo = before ++ tail) :
    step lexerS3 c = .next {c with state := sf,todo := active ++ tail} := by
  cases ready with
  | control control => exact control.actual todo
  | assign expression evaluated binding typed allowed =>
    simp only [List.cons_append] at todo
    simp only [step,perform,performStmt,todo,evaluated,Frame.write,binding,typed,
      Bind.bind,Except.bind,Pure.pure,Except.pure,ite_true]
  | load access binding typed allowed | loadLane access binding typed allowed =>
    simp only [List.cons_append] at todo
    simp only [step,perform,performStmt,todo,access.address,Frame.write,binding,typed,
      Bind.bind,Except.bind,Pure.pure,Except.pure,Bool.not_true,Bool.false_eq_true,ite_false,ite_true]
  | store access expression evaluated typed covered | storeLane access expression evaluated typed covered =>
    simp only [List.cons_append] at todo
    simp only [step,perform,performStmt,todo,access.address,evaluated,typed,storedState,Ty.bytes,
      Bind.bind,Except.bind,Pure.pure,Except.pure,Bool.not_true,Bool.false_eq_true,ite_false]
  | checkAccess ready nonempty evaluated valid =>
    simp only [List.cons_append] at todo
    simp only [step,perform,performStmt,todo,nonempty,evaluated,valid,
      Bool.false_eq_true,ite_false,ite_true,Bind.bind,Except.bind,Pure.pure,Except.pure]

variable {q : Program} {fn : Function} {P : EntryInput → Config → Prop}
variable {writes : EntryInput → Config → Addr → Prop} {mutable : List Name}
variable {i : Invocation q fn fn P}

def UsedRegions (i : Invocation q fn fn P) : Prop :=
  ∀ name ∈ syntaxBuffers fn.body, ∀ b,
    i.frozen.frame.buffer name = .ok b → PublicRegionFor i b.region b.role

theorem usedRegions_of_agree (regions : PublicRegionsAgree i) : UsedRegions i :=
  fun _ _ _ _ => publicRegionFor_of_agree regions

theorem OrdinaryStep.replay (interface : SameInterface q) (regions : UsedRegions i)
    (pair : Sync writes mutable i c d)
    (ready : OrdinaryStep fn i.af (writes i.af i.frozen) mutable c.frame c.state before sf active)
    (todoF : c.todo = before ++ i.frozen.todo) (todoV : d.todo = before ++ i.variant.todo)
    (nonempty : active ≠ []) (supported : TasksSupported fn active) :
    ∃ t u, step lexerS3 c = .next t ∧ Nonempty (Prefix q i.av d u) ∧ Sync writes mutable i t u := by
  cases ready with
  | control control => exact sync_control pair control todoF todoV nonempty supported
  | assign expression evaluated binding typed allowed =>
    obtain ⟨other,target,decl⟩ := pair.binding_match binding
    exact sync_assignment writes mutable i pair _ nonempty supported _ _ _ _ other
      todoF todoV binding target typed (by simpa only [decl] using typed) allowed expression evaluated
  | load access binding typed allowed =>
    have transport := regions _ access.used _ (by simpa only [pair.frozenEffect.1] using access.descriptor)
    exact sync_load interface transport pair _ nonempty supported todoF todoV access.declared
      access.expression access.address access.allowed access.role access.image binding typed allowed
  | loadLane access binding typed allowed =>
    have transport := regions _ access.used _ (by simpa only [pair.frozenEffect.1] using access.descriptor)
    exact sync_loadLane interface transport pair _ nonempty supported todoF todoV access.declared
      access.expression access.address access.allowed access.role access.image binding typed allowed
  | store access expression evaluated typed covered =>
    have transport := regions _ access.used _ (by simpa only [pair.frozenEffect.1] using access.descriptor)
    exact sync_store interface transport pair _ nonempty supported todoF todoV access.declared
      access.expression expression access.address access.allowed access.role access.image evaluated typed covered
  | storeLane access expression evaluated typed covered =>
    have transport := regions _ access.used _ (by simpa only [pair.frozenEffect.1] using access.descriptor)
    exact sync_storeLane interface transport pair _ nonempty supported todoF todoV access.declared
      access.expression expression access.address access.allowed access.role access.image evaluated typed covered
  | checkAccess ready nonemptyFields evaluated valid =>
    exact sync_checkAccess interface pair _ nonempty supported todoF todoV ready nonemptyFields evaluated valid

/-- Residual source coverage and confinement. All data concern only lexerS3.
In particular the active prefix must stay nonempty above the original entry
continuation, and a pending enclosing return cannot be stepped past and later
re-entered. Source access permission and per-step footprints remain explicit.
-/
def OrdinarySource (fn : Function) (a : EntryInput) (entry : Config)
    (footprint : Addr → Prop) (mutable : List Name) : Prop :=
  ∀ count n c t final active,
    Steps lexerS3 count {entry with todo := .stmt fn.body :: entry.todo} c →
    c.frame = entry.frame → c.callers = entry.callers →
    active ≠ [] → c.todo = active ++ entry.todo → TasksSupported fn active →
    ¬ CallHead c → step lexerS3 c = .next t → Steps lexerS3 n t final →
    (final.frame = entry.frame ∧ final.callers = entry.callers ∧
      ∃ es rest, final.todo = .stmt (.ret es) :: rest) →
    ∃ sf after_, OrdinaryStep fn a footprint mutable c.frame c.state active sf after_ ∧ after_ ≠ []

theorem internal_replay_of_source (interface : SameInterface q) (regions : UsedRegions i)
    (source : OrdinarySource fn i.af i.frozen (writes i.af i.frozen) mutable) :
    InternalReplay lexerS3 q i.av (Sync writes mutable i) (LocalStop i) := by
  intro n c d t final pair noCall next suffix_ stopped
  obtain ⟨active,nonempty,todoF,todoV,supported⟩ := pair.control
  obtain ⟨count,reached⟩ := pair.reached
  obtain ⟨sf,after_,ready,remaining⟩ := source count n c t final active reached
    pair.frozenEffect.1 pair.frozenEffect.2.1 nonempty todoF supported noCall next suffix_ stopped
  obtain ⟨actual,u,first,prefix_,related⟩ := ready.replay interface regions pair todoF todoV remaining
    (ready.supported supported)
  have same : actual = t := Transition.next.inj (first.symm.trans next)
  exact ⟨u,prefix_,same ▸ related⟩

#print axioms OrdinaryStep.replay
#print axioms OrdinaryStep.actual
#print axioms internal_replay_of_source
end S4Shape.Callee
