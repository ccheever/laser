import S6.ScanLine.Callees

/-!
[inferred] Flattened return equality alone does not identify a source value's
constructor. Syntactic return shapes provide that local composition adapter;
they assume no source completion and prove no helper joint.
-- @ref LLP 0002.003.001#8-the-s6-pilot — adapt the frozen observation interface locally.
-/
namespace S6.ScanLine.ResultShape
open Validator.Showcase.FragmentV1 S6.Surface
set_option maxRecDepth 16384

inductive Tag where
  | any | boolean | optionSize | integer (kind : IntTy)
  deriving DecidableEq

def Tag.holds : Tag → Val → Prop
  | .any,_ => True
  | .boolean,.bool _ => True
  | .optionSize,.optionSize _ => True
  | .integer k,.scalar k' (.bits width _) => k' = k ∧ width = k.width
  | _,_ => False

def booleanOp : Op → Prop
  | .eq | .ne | .lt | .le | .gt | .ge | .andThen | .orElse => True
  | _ => False

inductive ExprShape : Tag → Surface.Expr → Prop where
  | any : ExprShape .any e
  | boolean : ExprShape .boolean (.boolean b)
  | integer : ExprShape (.integer k) (.num k n)
  | binary (operation : booleanOp op) : ExprShape .boolean (.binary op lhs rhs)
  | noneSize : ExprShape .optionSize .noneSize
  | someSize : ExprShape .optionSize (.someSize e)
  | isNone : ExprShape .boolean (.isNone e)
  | cast : ExprShape (.integer k) (.cast e k)
  | group (shape : ExprShape tag e) : ExprShape tag (.group e)
  | newline (shape : ExprShape tag e) : ExprShape tag (.newline e)
  | conditional (yes : ExprShape tag y) (no : ExprShape tag n) :
      ExprShape tag (.conditional test y n)
  | matchNat (arms : ∀ arm ∈ choices, ExprShape tag arm.2) :
      ExprShape tag (.matchNat e choices)

mutual
  def BodyShape : Tag → List Surface.Stmt → Prop
    | .any,_ => True
    | _,[] => True
    | tag,stmt::rest => StmtShape tag stmt ∧ BodyShape tag rest
  def StmtShape : Tag → Surface.Stmt → Prop
    | .any,_ => True
    | tag,.earlyReturn e | tag,.result e => ExprShape tag e
    | tag,.branch _ yes no => BodyShape tag yes ∧ BodyShape tag no
    | tag,.elseIf _ yes next => BodyShape tag yes ∧ StmtShape tag next
    | tag,.loop _ _ _ body | tag,.annotatedLoop _ _ _ body | tag,.forRange _ _ _ body => BodyShape tag body
    | _,_ => True
end

theorem body_cons (code : BodyShape tag (stmt::rest)) : StmtShape tag stmt ∧ BodyShape tag rest := by
  cases tag <;> simp_all [BodyShape,StmtShape]

theorem body_append (left : BodyShape tag xs) (right : BodyShape tag ys) : BodyShape tag (xs++ys) := by
  cases tag with
  | any => simp only [BodyShape]
  | boolean | optionSize | integer _ =>
    induction xs with
    | nil => exact right
    | cons stmt rest ih => exact ⟨left.1,ih left.2⟩

theorem body_nil : BodyShape tag [] := by cases tag <;> trivial
theorem body_single (code : StmtShape tag stmt) : BodyShape tag [stmt] := by
  cases tag <;> first | trivial | exact ⟨code,True.intro⟩

theorem return_shape (code : StmtShape tag (.earlyReturn e)) : ExprShape tag e := by
  cases tag <;> first | exact .any | exact code
theorem result_shape (code : StmtShape tag (.result e)) : ExprShape tag e := by
  cases tag <;> first | exact .any | exact code
theorem branch_shape (code : StmtShape tag (.branch e yes no)) : BodyShape tag yes ∧ BodyShape tag no := by
  cases tag <;> simp_all [BodyShape,StmtShape]
theorem elseIf_shape (code : StmtShape tag (.elseIf e yes next)) : BodyShape tag yes ∧ StmtShape tag next := by
  cases tag <;> simp_all [BodyShape,StmtShape]
theorem loop_shape (code : StmtShape tag (.loop e inv rank body)) : BodyShape tag body := by
  cases tag <;> simp_all [BodyShape,StmtShape]
theorem annotated_shape (code : StmtShape tag (.annotatedLoop e inv rank body)) : BodyShape tag body := by
  cases tag <;> simp_all [BodyShape,StmtShape]
theorem range_shape (code : StmtShape tag (.forRange name lo hi body)) : BodyShape tag body := by
  cases tag <;> simp_all [BodyShape,StmtShape]

inductive UnaryShape : UnaryAction → Tag → Prop where
  | any : UnaryShape action .any
  | someSize : UnaryShape .someSize .optionSize
  | isNone : UnaryShape .isNone .boolean
  | cast : UnaryShape (.cast k) (.integer k)

inductive BinaryShape : Op → Tag → Prop where
  | any : BinaryShape op .any
  | boolean (operation : booleanOp op) : BinaryShape op .boolean

mutual
  inductive ExprStack (root : Tag) : Tag → Tag → List Kont → Prop where
    | binding (restCode : BodyShape mode rest) (tail : StmtStack root mode ks) :
        ExprStack root mode .any (.binding name mutable_ rest :: ks)
    | assignment (restCode : BodyShape mode rest) (tail : StmtStack root mode ks) :
        ExprStack root mode .any (.assignment target op lhs rest :: ks)
    | placeIndex (restCode : BodyShape mode rest) (tail : StmtStack root mode ks) :
        ExprStack root mode .any (.placeIndex buffer field op rhs rest :: ks)
    | discard (restCode : BodyShape mode rest) (tail : StmtStack root mode ks) :
        ExprStack root mode .any (.discard rest :: ks)
    | returnValue (tail : StmtStack root mode ks) : ExprStack root mode mode (.returnValue :: ks)
    | assertion (restCode : BodyShape mode rest) (tail : StmtStack root mode ks) :
        ExprStack root mode .any (.assertion rest :: ks)
    | branch (yesCode : BodyShape mode yes) (noCode : BodyShape mode no) (restCode : BodyShape mode rest)
        (tail : StmtStack root mode ks) : ExprStack root mode .any (.branch yes no rest :: ks)
    | whileInvariant (bodyCode : BodyShape mode body) (restCode : BodyShape mode rest)
        (flow : ∀ v, currentFlow = .returned v → mode.holds v) (tail : StmtStack root mode ks) :
        ExprStack root mode .any (.whileInvariant condition invariants remaining rank body rest previous currentFlow :: ks)
    | whileTest (bodyCode : BodyShape mode body) (restCode : BodyShape mode rest) (tail : StmtStack root mode ks) :
        ExprStack root mode .any (.whileTest condition invariants rank body rest previous :: ks)
    | whileRank (bodyCode : BodyShape mode body) (restCode : BodyShape mode rest) (tail : StmtStack root mode ks) :
        ExprStack root mode .any (.whileRank condition invariants rank body rest previous :: ks)
    | rangeLo (bodyCode : BodyShape mode body) (restCode : BodyShape mode rest) (tail : StmtStack root mode ks) :
        ExprStack root mode .any (.rangeLo name hi body rest :: ks)
    | rangeHi (bodyCode : BodyShape mode body) (restCode : BodyShape mode rest) (tail : StmtStack root mode ks) :
        ExprStack root mode .any (.rangeHi name lo body rest :: ks)
    | unary (operation : UnaryShape action tag) (tail : ExprStack root mode tag ks) :
        ExprStack root mode .any (.unary action :: ks)
    | binaryLeft (operation : BinaryShape op tag) (tail : ExprStack root mode tag ks) :
        ExprStack root mode .any (.binaryLeft op rhs :: ks)
    | binaryRight (operation : BinaryShape op tag) (tail : ExprStack root mode tag ks) :
        ExprStack root mode .any (.binaryRight op lhs :: ks)
    | conditional (yes : ExprShape tag y) (no : ExprShape tag n) (tail : ExprStack root mode tag ks) :
        ExprStack root mode .any (.conditional y n :: ks)
    | index (tail : ExprStack root mode .any ks) : ExprStack root mode .any (.index buffer field whole :: ks)
    | matchNat (arms : ∀ arm ∈ choices, ExprShape tag arm.2) (tail : ExprStack root mode tag ks) :
        ExprStack root mode .any (.matchNat choices :: ks)
    | recordField (tail : ExprStack root mode .any ks) :
        ExprStack root mode .any (.recordField name done_ rest :: ks)
    | argument (tail : ExprStack root mode .any ks) :
        ExprStack root mode .any (.argument fn param actual params args bindings copies reservations loans :: ks)

  inductive StmtStack (root : Tag) : Tag → List Kont → Prop where
    | nil : StmtStack root root []
    | whileBody (bodyCode : BodyShape mode body) (restCode : BodyShape mode rest) (tail : StmtStack root mode ks) :
        StmtStack root mode (.whileBody condition invariants rank body rest previous :: ks)
    | rangeBody (bodyCode : BodyShape mode body) (restCode : BodyShape mode rest) (tail : StmtStack root mode ks) :
        StmtStack root mode (.rangeBody name kind cursor limit old body rest :: ks)
    | callReturn (tail : ExprStack root mode .any ks) :
        StmtStack root .any (.callReturn caller copies loans readonly :: ks)
end

inductive Safe (root : Tag) : Control → List Kont → Prop where
  | expression (shape : ExprShape tag e) (stack : ExprStack root mode tag ks) : Safe root (.expression e) ks
  | value (shape : tag.holds v) (stack : ExprStack root mode tag ks) : Safe root (.value v) ks
  | statements (code : BodyShape mode body) (stack : StmtStack root mode ks) : Safe root (.statements body) ks
  | flow (shape : ∀ v, flow = .returned v → mode.holds v) (stack : StmtStack root mode ks) : Safe root (.flow flow) ks
  | failed : Safe root (.failed error) ks

end S6.ScanLine.ResultShape
