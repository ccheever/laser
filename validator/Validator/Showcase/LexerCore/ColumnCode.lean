import Validator.Showcase.LexerCore.ScanContinue
import Validator.Showcase.LexerCore.ScanLocal

/-!
[observed] The common column update is bodyLeftTail in the frozen body.
Its first guards compute a size; the remaining guards validate and unwrap u32.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — exact diagnostic-column conversion prefix.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan.Column

def arithmetic : Stmt := match bodyLeftTail with | .seq arithmetic _ => arithmetic | _ => .skip

def conversion : Stmt := match bodyLeftTail with | .seq _ (.seq conversion _) => conversion | _ => .skip

def writeColumn : Stmt := match bodyLeftTail with | .seq _ (.seq _ write) => write | _ => .skip

def keep : List Name := scanKeep.filter (· != "bad_col@1360")

 theorem body_shape : bodyLeftTail = .seq arithmetic (.seq conversion writeColumn) := rfl
 theorem arithmetic_shape : arithmetic =
  .seq (.seq (.guard (.safe .sub .unsigned (.local "$lhs26") (.local "$rhs27") 0 9007199254740991)
      ⟨"lexer.lsr",72,28,[]⟩ "E_OVERFLOW")
    (.seq (.assign "$lhs28" (.binary .sub .unsigned (.local "$lhs26") (.local "$rhs27")))
      (.assign "$rhs29" (.lit (u64 1)))))
  (.seq (.guard (.safe .add .unsigned (.local "$lhs28") (.local "$rhs29") 0 9007199254740991)
      ⟨"lexer.lsr",72,28,[]⟩ "E_OVERFLOW")
    (.seq (.assign "$conversionArg30" (.binary .add .unsigned (.local "$lhs28") (.local "$rhs29")))
      (.assign "$optionPayload31" (.lit (u32 0))))) := rfl
 theorem conversion_shape : conversion =
  .seq (.ite .skip (.inRange .unsigned (.local "$conversionArg30") 0 4294967295)
      (.assign "$optionPayload31" (.cast .w32 .unsigned (.local "$conversionArg30"))) .skip)
    (.seq (.assign "$receiver32" (.inRange .unsigned (.local "$conversionArg30") 0 4294967295))
      (.assign "$receiver33" (.local "$optionPayload31"))) := rfl
 theorem write_shape : writeColumn =
  .seq (.guard (.local "$receiver32") ⟨"lexer.lsr",72,15,[]⟩ "E_UNWRAP_NONE")
    (.seq (.assign "$assignmentRhs34" (.local "$receiver33"))
      (.assign "bad_col@1360" (.local "$assignmentRhs34"))) := rfl

structure Declarations (locals : List Local) : Prop where
  lhs28 : locals.find? (·.name == "$lhs28") = some ⟨"$lhs28",.int .w64 .unsigned .size,"$lhs28"⟩
  rhs29 : locals.find? (·.name == "$rhs29") = some ⟨"$rhs29",.int .w64 .unsigned .size,"$rhs29"⟩
  arg30 : locals.find? (·.name == "$conversionArg30") = some ⟨"$conversionArg30",.int .w64 .unsigned .size,"$conversionArg30"⟩
  payload31 : locals.find? (·.name == "$optionPayload31") = some ⟨"$optionPayload31",.int .w32 .unsigned .machine,"$optionPayload31"⟩
  receiver32 : locals.find? (·.name == "$receiver32") = some ⟨"$receiver32",.bool,"$receiver32"⟩
  receiver33 : locals.find? (·.name == "$receiver33") = some ⟨"$receiver33",.int .w32 .unsigned .machine,"$receiver33"⟩
  rhs34 : locals.find? (·.name == "$assignmentRhs34") = some ⟨"$assignmentRhs34",.int .w32 .unsigned .machine,"$assignmentRhs34"⟩
  bad : locals.find? (·.name == "bad_col@1360") = some ⟨"bad_col@1360",.int .w32 .unsigned .machine,"bad_col@1360"⟩

 theorem declarations : Declarations LaserFragment.fn_934.locals := ⟨rfl,rfl,rfl,rfl,rfl,rfl,rfl,rfl⟩
end Validator.Showcase.FragmentV1.Lexer.Scan.Column
