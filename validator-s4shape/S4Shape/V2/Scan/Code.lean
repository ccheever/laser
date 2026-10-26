import S4Shape.V2.FunctionSplit
import Validator.Showcase.LexerCore.ScanSplit.Contracts

/-!
[observed] Projections of the actual twice-cleaned V2 scan, not a replacement
body. Only the small outer-control certificates are normalized here.
-- @ref LLP 0002.003#118-s4-the-route — function-local shape refinement of the frozen scan.
-/
namespace S4Shape.V2.ScanProgress
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
set_option maxRecDepth 32768
set_option maxHeartbeats 0

def initialization : Stmt := match shapeScan.body with
  | .seq init _ => init | _ => .skip

def outer : Stmt := match shapeScan.body with
  | .seq _ (.seq loop _) => loop | _ => .skip

def prep : Stmt := match outer with
  | .while p _ _ _ => p | _ => .skip

def condition : Expr := match outer with
  | .while _ e _ _ => e | _ => .lit (.bool false)

def annotation : LoopAnn := match outer with
  | .while _ _ ann _ => ann
  | _ => ⟨"unreachable", [], .lit (.bits .w64 0), {}, [], [], []⟩

def body : Stmt := match outer with
  | .while _ _ _ b => b | _ => .skip

def ret : Stmt := .ret [.lit (u32 0)]

/-- The actual simplified outer annotation, including its original sites. -/
def expectedAnnotation : LoopAnn :=
  let i := Expr.local "i@1393"
  let e := Expr.local "end@1289"
  let le := Expr.binary .le .unsigned i e
  let invSite : Site := ⟨"lexer.lsr",62,17,[]⟩
  ⟨"while@1405",[⟨.orElse (.boolNot le) (.lit (.bool true)),invSite⟩,
      ⟨.andThen le (.binary .le .unsigned e (.len "b")),invSite⟩],
    .binary .sub .unsigned e i,⟨"lexer.lsr",62,3,[]⟩,
    [⟨.safe .sub .unsigned e i 0 9007199254740991,⟨"lexer.lsr",62,54,[]⟩⟩],[],[]⟩

/-- The finite syntax frontier is explicit because `Rewrite.same` invokes
an opaque pretty printer. No equality justified only by runtime evaluation is
accepted here. The remaining fields certify just cursor initialization and condition preparation. -/
structure CodeRows : Prop where
  initialization_shape : initialization = .seq .skip (.assign "i@1393" (.local "start@1300"))
  prep_shape : prep = .seq .skip .skip
  condition_shape : condition =
    .binary .lt .unsigned (.local "i@1393") (.local "end@1289")

theorem params_eq : shapeScan.params = LaserFragment.fn_934.params := by snapshot_rfl

theorem name_eq : shapeScan.name = "scan_line" := by snapshot_rfl

def headTasks (previous : Option (List Nat)) (tail : List Task) : List Task :=
  .loopHead prep condition annotation body previous :: tail

def marker (finish cursor : Nat) (tail : List Task) : List Task :=
  .loopNext prep condition annotation body [finish-cursor] :: tail

#print axioms params_eq
#print axioms name_eq
end S4Shape.V2.ScanProgress
