import S4Shape.Callee.SourceAccess
import S4Shape.Callee.SourceHead

-- @ref LLP 0002.003#118-s4-the-route — source-only certificates for every successful atomic head, including unlogged access propositions.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.Symbolic (bind_ok)
open Lower.FragmentV1.Simulation
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

def BufferSyntax (fn : Function) (buffer : Name) (expr : Expr) : Prop :=
  V2.ScanValues.DeclaredBuffer fn buffer ∧ buffer ∈ syntaxBuffers fn.body ∧ ExprSupported fn expr

def AtomSupported (fn : Function) (mutable : List Name) : Task → Prop
  | .stmt (.assign name expr) => ExprSupported fn expr ∧
    (name ∈ fn.params.flatMap paramNames → name ∈ mutable)
  | .stmt (.load name buffer expr _ _) | .stmt (.loadLane name buffer expr _) =>
    BufferSyntax fn buffer expr ∧ (name ∈ fn.params.flatMap paramNames → name ∈ mutable)
  | .stmt (.store buffer expr _ value _) | .stmt (.storeLane buffer expr value _) =>
    BufferSyntax fn buffer expr ∧ ExprSupported fn value
  | .stmt (.checkAccess buffer expr ..) => BufferSyntax fn buffer expr
  | _ => True

theorem atomSupported_of_origin (cert : ordinarySyntaxSupported fn mutable = true)
    (origin : TaskOrigin fn task) (atom : IsAtom task) : AtomSupported fn mutable task := by
  have buffers : ∀ name ∈ taskBuffers task,
      V2.ScanValues.DeclaredBuffer fn name ∧ name ∈ syntaxBuffers fn.body :=
    fun name member => ⟨syntax_buffers_sound cert (origin.1 name member),origin.1 name member⟩
  have writes : ∀ name ∈ taskWrites task, name ∈ fn.params.flatMap paramNames → name ∈ mutable :=
    fun name member => syntax_writes_sound cert (origin.2 name member)
  cases task with
  | stmt stmt =>
    cases stmt <;> simp only [IsAtom] at atom
    all_goals try contradiction
    all_goals simp_all only [AtomSupported,BufferSyntax,ExprSupported,taskBuffers,taskWrites,
      syntaxBuffers,ordinaryWrites,List.mem_cons,List.not_mem_nil,or_false,List.mem_append]
    all_goals grind
  | _ => cases atom

theorem mapM_all_values {α β : Type} {xs : List α} {ys : List β} {x : α} {y : β}
    {action : α → EvalM β} {test : β → Bool}
    (mapped : xs.mapM action = .ok ys) (valid : ys.all test = true)
    (member : x ∈ xs) (evaluated : action x = .ok y) : test y = true := by
  induction xs generalizing ys with
  | nil => cases member
  | cons head rest ih =>
    simp only [List.mapM_cons] at mapped
    obtain ⟨first,firstEq,mapped⟩ := bind_ok.mp mapped
    obtain ⟨tail,tailEq,mapped⟩ := bind_ok.mp mapped
    have equal : first :: tail = ys := Except.ok.inj mapped
    subst ys
    have parts := Bool.and_eq_true_iff.mp valid
    rcases List.mem_cons.mp member with rfl | member
    · have same : first = y := Except.ok.inj (firstEq.symm.trans evaluated)
      exact same ▸ parts.1
    · exact ih tailEq parts.2 member

theorem ordinaryStep_of_atom (atom : IsAtom task) (support : AtomSupported fn mutable task)
    (authority : ∀ name ∈ syntaxBuffers fn.body, ∀ b, c.frame.buffer name = .ok b →
      BufferAuthority lexerS3 a b)
    (descriptors : ∀ name ∈ syntaxBuffers fn.body, ∀ b, c.frame.buffer name = .ok b →
      b.role ≠ .frames ∧ b.region ≠ "$image")
    (covered : ∀ event : Access, t.state.accesses = event :: c.state.accesses → event.write = true →
      ∀ j, j < event.bytes → footprint (event.addr + BitVec.ofNat 64 j))
    (todo : c.todo = task :: (rest ++ tail)) (next : step lexerS3 c = .next t) :
    ∃ sf, OrdinaryStep fn a footprint mutable c.frame c.state (task :: rest) sf rest := by
  have actual := perform_of_next next
  cases task with
  | stmt stmt =>
    cases stmt <;> simp only [IsAtom] at atom
    all_goals try contradiction
    case assign name expr =>
      obtain ⟨value,state,evaluated,written,shape⟩ := Statements.assign_source lexerS3 c t _ name expr
        (by rw [todo_update_eq todo]; exact next)
      obtain ⟨binding,found,typed,rfl⟩ := Statements.write_effect written
      exact ⟨_,.assign support.1 evaluated found typed support.2⟩
    case load name buffer expr field check =>
      obtain ⟨b,fld,addr,state,address,written,shape⟩ := Statements.load_source lexerS3 c t _ name buffer expr field check
        (by rw [todo_update_eq todo]; exact next)
      obtain ⟨lookup,allowed⟩ := accessAddress_allowed (authority buffer support.1.2.1) address
      obtain ⟨role,image⟩ := descriptors buffer support.1.2.1 b lookup
      obtain ⟨binding,found,typed,rfl⟩ := Statements.write_effect written
      exact ⟨_,.load ⟨support.1.1,support.1.2.1,lookup,support.1.2.2,address,allowed,role,image⟩
        found typed support.2⟩
    case store buffer expr field valueExpr check =>
      obtain ⟨b,fld,addr,value,address,evaluated,typed,shape⟩ := Statements.store_source lexerS3 c t _ buffer expr field valueExpr check
        (by rw [todo_update_eq todo]; exact next)
      obtain ⟨lookup,allowed⟩ := accessAddress_allowed (authority buffer support.1.2.1) address
      obtain ⟨role,image⟩ := descriptors buffer support.1.2.1 b lookup
      exact ⟨_,.store ⟨support.1.1,support.1.2.1,lookup,support.1.2.2,address,allowed,role,image⟩
        support.2 evaluated typed (covered _ (by rw [shape]; rfl) rfl)⟩
    case loadLane name buffer expr check =>
      simp only [perform,performStmt,todo] at actual
      obtain ⟨⟨b,addr,ok⟩,address,actual⟩ := bind_ok.mp actual
      cases ok with
      | false => cases actual
      | true =>
        simp only [Bool.not_true,Bool.false_eq_true,ite_false] at actual
        obtain ⟨state,written,actual⟩ := bind_ok.mp actual
        obtain ⟨lookup,allowed⟩ := laneAddress_allowed (authority buffer support.1.2.1) address
        obtain ⟨role,image⟩ := descriptors buffer support.1.2.1 b lookup
        obtain ⟨binding,found,typed,rfl⟩ := Statements.write_effect written
        exact ⟨_,.loadLane ⟨support.1.1,support.1.2.1,lookup,support.1.2.2,address,allowed,role,image⟩
          found typed support.2⟩
    case storeLane buffer expr valueExpr check =>
      simp only [perform,performStmt,todo] at actual
      obtain ⟨⟨b,addr,ok⟩,address,actual⟩ := bind_ok.mp actual
      cases ok with
      | false => cases actual
      | true =>
        simp only [Bool.not_true,Bool.false_eq_true,ite_false] at actual
        obtain ⟨value,evaluated,actual⟩ := bind_ok.mp actual
        cases typed : Ty.lane128.accepts value with
        | false => simp only [typed,Bool.not_false,ite_true] at actual; cases actual
        | true =>
          simp only [typed,Bool.not_true,Bool.false_eq_true,ite_false] at actual
          have shape := (Transition.next.inj (Except.ok.inj actual)).symm
          obtain ⟨lookup,allowed⟩ := laneAddress_allowed (authority buffer support.1.2.1) address
          obtain ⟨role,image⟩ := descriptors buffer support.1.2.1 b lookup
          exact ⟨_,.storeLane ⟨support.1.1,support.1.2.1,lookup,support.1.2.2,address,allowed,role,image⟩
            support.2 evaluated typed (covered _ (by rw [shape]; rfl) rfl)⟩
    case checkAccess buffer expr fields write check =>
      simp only [perform,performStmt,todo] at actual
      cases nonempty : fields.isEmpty with
      | true => simp only [nonempty,ite_true] at actual; cases actual
      | false =>
        simp only [nonempty,Bool.false_eq_true,ite_false] at actual
        obtain ⟨addresses,mapped,actual⟩ := bind_ok.mp actual
        cases valid : addresses.all (fun (_,_,_,ok) => ok) with
        | false => simp only [valid,Bool.false_eq_true,ite_false] at actual; cases actual
        | true =>
          refine ⟨_,.checkAccess ⟨support.1,support.2.2,?_⟩ nonempty mapped valid⟩
          intro field member b fld addr ok address
          have checked : ok = true := mapM_all_values mapped valid member address
          subst ok
          obtain ⟨lookup,allowed⟩ := accessAddress_allowed (authority buffer support.2.1) address
          exact ⟨allowed,descriptors buffer support.2.1 b lookup⟩
  | _ => cases atom

#print axioms atomSupported_of_origin
#print axioms ordinaryStep_of_atom
end S4Shape.Callee
