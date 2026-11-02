import CheckCost.Contract.Keyed
namespace CheckCost.Contract
open Validator.Showcase.FragmentV1
set_option maxRecDepth 65536
set_option maxHeartbeats 0

-- [observed] Constructor equations avoid requesting the mutual definition's lane equations.
theorem infer_local_rule (f : Frame) (n : Name) :
    infer f (.local n) = (do pure (← f.binding n).decl.ty) := by rfl
theorem infer_bool_rule (f : Frame) (b : Bool) : infer f (.lit (.bool b)) = pure .bool := by rfl
theorem infer_bits_rule (f : Frame) (w : Width) (v : BitVec w.bits) :
    infer f (.lit (.bits w v)) = pure (.int w .unsigned) := by rfl
theorem infer_len_rule (f : Frame) (n : Name) :
    infer f (.len n) = (do discard (f.buffer n); pure (.int .w64 .unsigned .size)) := by rfl
theorem infer_unary_rule (f : Frame) (op : UnOp) (sign : Signedness) (e : Expr) :
    infer f (.unary op sign e) = (do
      let (w, _) ← intType (← infer f e)
      pure (if op == .ctz || op == .clz then .int .w32 .unsigned else .int w sign)) := by rfl
theorem infer_binary_rule (f : Frame) (op : BinOp) (sign : Signedness) (a b : Expr) :
    infer f (.binary op sign a b) = (do
      let ta ← infer f a
      let tb ← infer f b
      if (op == .eq || op == .ne) && ta == .bool then
        requireShape .bool tb
        pure .bool
      else
        let (w, _) ← intType ta
        let (w', _) ← intType tb
        if op != .shl && op != .shr && w != w' then throw "static integer width mismatch"
        pure (if op == .eq || op == .ne || op == .lt || op == .le || op == .gt || op == .ge
          then .bool else .int w sign)) := by rfl
theorem infer_and_rule (f : Frame) (a b : Expr) :
    infer f (.andThen a b) = (do requireShape .bool (← infer f a); requireShape .bool (← infer f b); pure .bool) := by rfl
theorem infer_or_rule (f : Frame) (a b : Expr) :
    infer f (.orElse a b) = (do requireShape .bool (← infer f a); requireShape .bool (← infer f b); pure .bool) := by rfl
theorem infer_not_rule (f : Frame) (e : Expr) :
    infer f (.boolNot e) = (do requireShape .bool (← infer f e); pure .bool) := by rfl
theorem infer_cast_rule (f : Frame) (w : Width) (sign : Signedness) (e : Expr) :
    infer f (.cast w sign e) = (do discard (intType (← infer f e)); pure (.int w sign)) := by rfl
theorem infer_range_rule (f : Frame) (sign : Signedness) (e : Expr) (lo hi : Int) :
    infer f (.inRange sign e lo hi) = (do discard (intType (← infer f e)); pure .bool) := by rfl
theorem infer_safe_rule (f : Frame) (op : BinOp) (sign : Signedness) (a b : Expr) (lo hi : Int) :
    infer f (.safe op sign a b lo hi) = (do
      let (w, _) ← intType (← infer f a)
      let (w', _) ← intType (← infer f b)
      if op != .shl && op != .shr && w != w' then throw "static safe width mismatch"
      if ![BinOp.add, .sub, .mul, .div, .rem, .shl, .shr].contains op then throw "static safe operator"
      pure .bool) := by rfl
theorem infer_list_nil_rule (f : Frame) : inferList f [] = pure [] := by rfl
theorem infer_list_cons_rule (f : Frame) (e : Expr) (es : List Expr) :
    inferList f (e :: es) = (do pure ((← infer f e) :: (← inferList f es))) := by rfl
end CheckCost.Contract
