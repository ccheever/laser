import S4Shape.V2.RootMemory.AttributeMemory

-- @ref LLP 0002.003#118-s4-the-route — exact quoted attribute-clear body and finite tracked-store certificate.
namespace S4Shape.V2.RootMemory.AttributeCode
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open RootSplit RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def success : Stmt := match Stages.recovery with | .ite _ _ _ s => s | _ => .skip
def attributes : Stmt := left success
def preparation : Stmt := match attributes with | .ite p _ _ _ => p | _ => .skip
def condition : Expr := match attributes with | .ite _ e _ _ => e | _ => .lit (.bool false)
def yes : Stmt := match attributes with | .ite _ _ s _ => s | _ => .skip
def loop : Stmt := right (right (right yes))
def prep : Stmt := match loop with | .while p _ _ _ => p | _ => .skip
def test : Expr := match loop with | .while _ e _ _ => e | _ => .lit (.bool false)
def ann : LoopAnn := match loop with | .while _ _ a _ => a | _ => Stages.annotation
def body : Stmt := match loop with | .while _ _ _ b => b | _ => .skip

theorem loop_shape : loop = .while prep test ann body := rfl
theorem prep_shape : prep = .assign "j@8550" (.local "$rangeCursor306") := rfl
theorem test_shape : test = .binary .lt .unsigned (.local "$rangeCursor306") (.local "$rangeEnd305") := rfl
theorem invariants_shape : ann.invariants =
  [⟨.binary .ge .unsigned (.local "$rangeCursor306") (.lit (u64 0)),⟨"lexer.lsr",310,9,[]⟩⟩] := rfl
theorem rank_shape : ann.rank = .binary .sub .unsigned (.lit (u64 9007199254740991)) (.local "$rangeCursor306") := rfl
theorem yes_shape : yes = .seq (left yes) (.seq (left (right yes)) (.seq (left (right (right yes))) loop)) := rfl
theorem attributes_shape : attributes = .ite preparation condition yes .skip := rfl
theorem condition_shape : condition = .orElse
  (.boolNot (.binary .eq .unsigned (.local "s@5117.first") (.lit (u32 1))))
  (.boolNot (.binary .eq .unsigned (.local "s@5117.second") (.lit (u32 33)))) := rfl

theorem body_shape : body = .seq
  (.seq .skip (.seq
    (.guard (.binary .lt .unsigned (.local "j@8550") (.len "levels")) ⟨"lexer.lsr",311,11,[]⟩ "E_INDEX_OUT_OF_RANGE")
    (.checkAccess "levels" (.local "j@8550") ["attributes"] true (.guard ⟨"lexer.lsr",311,11,[]⟩ "E_INDEX_OUT_OF_RANGE"))))
  (.seq .skip (.seq
    (.store "levels" (.local "j@8550") "attributes" (.lit (.bool false)) (.guard ⟨"lexer.lsr",311,11,[]⟩ "E_INDEX_OUT_OF_RANGE"))
    (.seq (.guard (.safe .add .unsigned (.local "$rangeCursor306") (.lit (u64 1)) 0 9007199254740991)
      ⟨"lexer.lsr",310,9,[]⟩ "E_OVERFLOW")
      (.assign "$rangeCursor306" (.binary .add .unsigned (.local "$rangeCursor306") (.lit (u64 1))))))) := rfl

def headerEnv (i count : Nat) : Symbolic.Env := [("$rangeCursor306",u64 i),("$rangeEnd305",u64 count)]
def bodyEnv (env : Symbolic.Env) (i : Nat) : Symbolic.Env := ("$rangeCursor306",u64 (i+1))::env

private theorem cursor_decl : shapeRoot.locals.find? (fun d => decide (d.name = "$rangeCursor306")) =
  some ⟨"$rangeCursor306",.int .w64 .unsigned .size,"$rangeCursor306"⟩ := rfl
private theorem index_decl : shapeRoot.locals.find? (fun d => decide (d.name = "j@8550")) =
  some ⟨"j@8550",.int .w64 .unsigned .size,"j@8550"⟩ := rfl

theorem prep_exec (i count : Nat) :
    Hoare.CoreRules.Symbolic.exec shapeRoot.locals keep Hoare.CoreRules.Symbolic.noLengths (headerEnv i count) prep =
      .ok (("j@8550",u64 i)::headerEnv i count,none) := by
  rw [prep_shape]
  apply Hoare.CoreRules.Symbolic.pure_assign (value := u64 i) _ index_decl (by decide +kernel) rfl
  rfl

def setupEnv1 (count : Nat) : Symbolic.Env := ("$rangeEnd305",u64 count)::Structural.setupEnv0 count
def setupEnv2 (count : Nat) : Symbolic.Env := ("j@8550",u64 0)::setupEnv1 count
def setupEnv3 (count : Nat) : Symbolic.Env := ("$rangeCursor306",u64 0)::setupEnv2 count

theorem setup1_exec (count : Nat) :
    Hoare.CoreRules.Symbolic.exec shapeRoot.locals keep Hoare.CoreRules.Symbolic.noLengths (Structural.setupEnv0 count)
      (left yes) = .ok (setupEnv1 count,none) := rfl
theorem setup2_exec (count : Nat) :
    Hoare.CoreRules.Symbolic.exec shapeRoot.locals keep Hoare.CoreRules.Symbolic.noLengths (setupEnv1 count)
      (left (right yes)) = .ok (setupEnv2 count,none) := rfl
theorem setup3_exec (count : Nat) :
    Hoare.CoreRules.Symbolic.exec shapeRoot.locals keep Hoare.CoreRules.Symbolic.noLengths (setupEnv2 count)
      (left (right (right yes))) = .ok (setupEnv3 count,none) := rfl

theorem body_exec (a : EntryInput) (model : State) (i : Nat) (env : Symbolic.Env)
    (index : i < 5793) (hj : read env "j@8550" = .ok (u64 i))
    (hi : read env "$rangeCursor306" = .ok (u64 i)) :
    execTracked (storeAtom (attrLookup a) levelLengths) shapeRoot.locals keep levelLengths
      (env,model) body = .ok ((bodyEnv env i,
        storedState model (levelBuffer a) attrField (levelAddress a i 8) (.bool false)
          ⟨"lexer.lsr",311,11,[]⟩),none) := by
  have sum : evalBinary .add .unsigned (u64 i) (u64 1) = .ok (u64 (i+1)) := by
    simp only [u64,Hoare.CoreRules.unsigned_add]
    rw [← BitVec.ofNat_add]
  dsimp only [u64] at sum
  have safe := Hoare.CoreRules.safe_size_add i 1 (by omega)
  rw [body_shape]
  simp [execTracked,storeAtom,attrLookup,attrField,levelLengths,keep,bodyEnv,Symbolic.eval,
    hj,hi,Hoare.CoreRules.unsigned_lt,u64,Ty.accepts,Value.asNat,Value.asBool,cursor_decl,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq,
    Width.bits,Nat.mod_eq_of_lt (show i < 2^64 by omega),index,safe,sum]
  rfl

#print axioms body_exec
end S4Shape.V2.RootMemory.AttributeCode
