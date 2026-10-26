import S4Shape.Callee.ControlEval

-- @ref LLP 0002.003#118-s4-the-route — syntax certificates cover ordinary expressions, descriptors and protected formals.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open V2.ScanValues (exprBuffers DeclaredBuffer)

def bufferDeclared (fn : Function) (name : Name) : Bool :=
  fn.params.any (fun param => match param with
    | .buffer spec => spec.name == name
    | _ => false) || lexerS3.constants.any (fun pool => pool.name == name)

theorem bufferDeclared_sound (cert : bufferDeclared fn name = true) : DeclaredBuffer fn name := by
  simp only [bufferDeclared,Bool.or_eq_true,List.any_eq_true] at cert
  rcases cert with ⟨param,member,named⟩ | ⟨pool,member,named⟩
  · cases param with
    | value _ | inout _ => cases named
    | buffer spec => exact Or.inl ⟨spec,member,beq_iff_eq.mp named⟩
  · exact Or.inr ⟨pool,member,beq_iff_eq.mp named⟩

def clauseBuffers (clauses : List Clause) : List Name :=
  clauses.flatMap (fun clause => exprBuffers clause.proposition)

def annotationBuffers (ann : LoopAnn) : List Name :=
  clauseBuffers ann.invariants ++ clauseBuffers ann.iterationInvariants ++
    clauseBuffers ann.rankChecks ++ exprBuffers ann.rank ++ clauseBuffers ann.extraRanks

def syntaxBuffers : Stmt → List Name
  | .assign _ expr | .guard expr .. => exprBuffers expr
  | .fact clause | .invariant clause => exprBuffers clause.proposition
  | .checkAccess buffer expr .. | .load _ buffer expr .. | .loadLane _ buffer expr .. =>
    buffer :: exprBuffers expr
  | .store buffer expr _ value _ | .storeLane buffer expr value _ =>
    buffer :: (exprBuffers expr ++ exprBuffers value)
  | .ret es => es.flatMap exprBuffers
  | .seq a b => syntaxBuffers a ++ syntaxBuffers b
  | .ite prep condition yes no =>
    syntaxBuffers prep ++ exprBuffers condition ++ syntaxBuffers yes ++ syntaxBuffers no
  | .while prep condition ann body =>
    syntaxBuffers prep ++ exprBuffers condition ++ annotationBuffers ann ++ syntaxBuffers body
  | _ => []

def ordinaryWrites : Stmt → List Name
  | .assign name _ | .load name .. | .loadLane name .. => [name]
  | .seq a b => ordinaryWrites a ++ ordinaryWrites b
  | .ite prep _ yes no => ordinaryWrites prep ++ ordinaryWrites yes ++ ordinaryWrites no
  | .while prep _ _ body => ordinaryWrites prep ++ ordinaryWrites body
  | _ => []

/-- Calls are deliberately absent: their destination/borrow obligations belong
to CallSites. This certificate concerns only ordinary statements. -/
def ordinarySyntaxSupported (fn : Function) (mutable : List Name) : Bool :=
  (syntaxBuffers fn.body).all (bufferDeclared fn) &&
  (ordinaryWrites fn.body).all (fun name =>
    !(fn.params.flatMap paramNames).contains name || mutable.contains name)

theorem syntax_buffers_sound (cert : ordinarySyntaxSupported fn mutable = true)
    (member : name ∈ syntaxBuffers fn.body) : DeclaredBuffer fn name := by
  have buffers := (Bool.and_eq_true_iff.mp cert).1
  exact bufferDeclared_sound (List.all_eq_true.mp buffers name member)

theorem syntax_writes_sound (cert : ordinarySyntaxSupported fn mutable = true)
    (member : name ∈ ordinaryWrites fn.body) (formal : name ∈ fn.params.flatMap paramNames) :
    name ∈ mutable := by
  have assigned := List.all_eq_true.mp (Bool.and_eq_true_iff.mp cert).2 name member
  simpa only [List.contains_iff_mem.mpr formal,Bool.not_true,Bool.false_or,List.contains_iff_mem] using assigned

/-- Every finite normal path through this syntax must encounter a local return.
This is a syntax certificate only; the scope-confinement theorem connecting it
to arbitrary machine prefixes is a separate source obligation. -/
def hasLocalReturn : Stmt → Bool
  | .ret _ => true
  | .seq a b => hasLocalReturn a || hasLocalReturn b
  | .ite prep _ yes no => hasLocalReturn prep || (hasLocalReturn yes && hasLocalReturn no)
  | _ => false

def bufferUses (fn : Function) (names : List Name) : Bool :=
  (syntaxBuffers fn.body).all names.contains

theorem bufferUses_sound (cert : bufferUses fn names = true)
    (member : name ∈ syntaxBuffers fn.body) : name ∈ names :=
  List.contains_iff_mem.mp (List.all_eq_true.mp cert name member)

#print axioms bufferDeclared_sound
#print axioms syntax_buffers_sound
#print axioms syntax_writes_sound
end S4Shape.Callee
