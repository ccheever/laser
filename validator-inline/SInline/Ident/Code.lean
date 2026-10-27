import SInline.Ident.ReadAlpha
import SInline.Instances
import SInline.EmitSites
import S4Shape.V2.IdentLoop

-- @ref LLP 0002.003#118-s4-the-route — the cloned identifier is the literal V2 body under its one actual name map.
namespace SInline.Ident
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple
open S4Shape.V2.IdentProof (letterExpr wordExpr)
open Sites S4Shape
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def names : Name → Name := ident00Plan.name

def callerReadonly : List Name := S4Shape.V2.shapeScan.locals.map (·.name) |>.filter (· != "$callResult71")
def rangeProtected : List Name := callerReadonly ++ [names "start@811",names "limit@824"]
def identLocals : List Local := inlineScan.locals

def identAnn : LoopAnn :=
  ⟨"shape_ident",[⟨Rewrite.bin .le (.local (names "i@857")) (.local (names "limit@824")),{}⟩],
    Rewrite.bin .sub (.local (names "limit@824")) (.local (names "i@857")),{},[],[],[]⟩

def identBody : Stmt := Alpha.statement names id S4Shape.V2.IdentProof.identBody

def rangeCond : Expr := Rewrite.bin .lt (.local (names "i@857")) (.local (names "limit@824"))
def rangeLoop : Stmt := .while .skip rangeCond identAnn identBody

def identCode : Stmt := block [
  .assign (names "i@857") (.local (names "start@811")),rangeLoop,.ret [.local (names "i@857")]]

theorem body_eq : ident00Plan.body = identCode := rfl

theorem loop_eq : Alpha.statement names id S4Shape.V2.IdentProof.rangeLoop = rangeLoop := rfl

theorem types : ∀ decl ∈ S4Shape.V2.IdentProof.identLocals,
    (identLocals.find? (·.name == names decl.name)).map (·.ty) = some decl.ty := by decide +kernel

theorem caller_writable : ∀ n, n ∉ S4Shape.V2.IdentProof.rangeProtected → names n ∉ callerReadonly := by
  apply Plan.writable ident00Plan S4Shape.V2.IdentProof.rangeProtected callerReadonly
  · decide +kernel
  · intro value member
    apply distinct_take ident00Plan.privatePrefix value 5 (by decide +kernel)
    have checked : ∀ value ∈ callerReadonly,
        value.toList.take 5 ≠ ident00Plan.privatePrefix.toList.take 5 := by decide +kernel
    exact checked value member

theorem writable : ∀ n, n ∉ S4Shape.V2.IdentProof.rangeProtected → names n ∉ rangeProtected := by
  intro n fresh member
  rcases List.mem_append.mp member with old | parameter
  · exact caller_writable n fresh old
  · simp only [List.mem_cons,List.mem_nil_iff,or_false] at parameter
    rcases parameter with equal | equal
    · exact fresh (by rw [ident00_names equal]; exact List.mem_cons_self)
    · exact fresh (by rw [ident00_names equal]; exact List.mem_cons_of_mem _ List.mem_cons_self)

def rangeEnv (start limit cursor : Nat) : Hoare.Symbolic.Env :=
  [(names "i@857",u64 cursor),(names "start@811",u64 start),(names "limit@824",u64 limit)]

def shapeFetch (a : EntryInput) (m : Mem) : Fetch := byteFetch "b" a.source (a.n+64) m

noncomputable def rangeExec (a : EntryInput) (m : Mem) (env : Hoare.Symbolic.Env) (stmt : Stmt) :=
  execControl (Primitive.rangeReadAtom identLocals rangeProtected a m (names "i@857") (names "$shapeNext") {} (shapeFetch a m))
    identLocals rangeProtected (sourceLengths a) env stmt

#print axioms writable
end SInline.Ident
