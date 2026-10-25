import Validator.Showcase.LexerCore.RootSplit.Contracts

/-!
[observed] Exact scalar subtrees and declaration lookups of the frozen root.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — keep normalization local to the physical-line slice.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootPhysical


theorem decl0 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$compoundPlace48")) = some { name := "$compoundPlace48", ty := Ty.int (Width.w32) (Signedness.unsigned) (SourceKind.machine), root := "$compoundPlace48" } := rfl
theorem decl1 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$assignmentRhs49")) = some { name := "$assignmentRhs49", ty := Ty.int (Width.w32) (Signedness.unsigned) (SourceKind.machine), root := "$assignmentRhs49" } := rfl
theorem decl2 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "s@5117.line")) = some { name := "s@5117.line", ty := Ty.int (Width.w32) (Signedness.unsigned) (SourceKind.machine), root := "s@5117" } := rfl
theorem decl3 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$initializer50")) = some { name := "$initializer50", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$initializer50" } := rfl
theorem decl4 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "physical_end@5453")) = some { name := "physical_end@5453", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "physical_end@5453" } := rfl
theorem decl5 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$lhs51")) = some { name := "$lhs51", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$lhs51" } := rfl
theorem decl6 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$rhs52")) = some { name := "$rhs52", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$rhs52" } := rfl
theorem decl7 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$shortCircuitLeft53")) = some { name := "$shortCircuitLeft53", ty := Ty.bool, root := "$shortCircuitLeft53" } := rfl
theorem decl8 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$shortCircuitResult54")) = some { name := "$shortCircuitResult54", ty := Ty.bool, root := "$shortCircuitResult54" } := rfl
theorem decl9 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$index55")) = some { name := "$index55", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$index55" } := rfl
theorem decl10 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$loadField56")) = some { name := "$loadField56", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$loadField56" } := rfl
theorem decl11 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$equalityLeft57")) = some { name := "$equalityLeft57", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$equalityLeft57" } := rfl
theorem decl12 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$equalityRight58")) = some { name := "$equalityRight58", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$equalityRight58" } := rfl
theorem decl13 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$compoundPlace59")) = some { name := "$compoundPlace59", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$compoundPlace59" } := rfl
theorem decl14 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$assignmentRhs60")) = some { name := "$assignmentRhs60", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$assignmentRhs60" } := rfl
theorem decl15 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$lhs62")) = some { name := "$lhs62", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$lhs62" } := rfl
theorem decl16 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$rhs63")) = some { name := "$rhs63", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$rhs63" } := rfl
theorem decl17 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$lhs64")) = some { name := "$lhs64", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$lhs64" } := rfl
theorem decl18 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$rhs65")) = some { name := "$rhs65", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$rhs65" } := rfl
theorem decl19 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$ifResult61")) = some { name := "$ifResult61", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$ifResult61" } := rfl
theorem decl20 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$initializer66")) = some { name := "$initializer66", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$initializer66" } := rfl
theorem decl21 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "next@5638")) = some { name := "next@5638", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "next@5638" } := rfl
theorem decl22 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$callArgument67")) = some { name := "$callArgument67", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$callArgument67" } := rfl
theorem decl23 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$callArgument68")) = some { name := "$callArgument68", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$callArgument68" } := rfl
theorem decl24 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$callResult69")) = some { name := "$callResult69", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$callResult69" } := rfl
theorem decl25 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$initializer70")) = some { name := "$initializer70", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$initializer70" } := rfl
theorem decl26 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "end@5725")) = some { name := "end@5725", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "end@5725" } := rfl
theorem decl27 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$initializer71")) = some { name := "$initializer71", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$initializer71" } := rfl
theorem decl28 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "pos@5780")) = some { name := "pos@5780", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "pos@5780" } := rfl
theorem decl29 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$initializer72")) = some { name := "$initializer72", ty := Ty.bool, root := "$initializer72" } := rfl
theorem decl30 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "tab@5805")) = some { name := "tab@5805", ty := Ty.bool, root := "tab@5805" } := rfl
theorem decl31 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$lhs73")) = some { name := "$lhs73", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$lhs73" } := rfl
theorem decl32 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$rhs74")) = some { name := "$rhs74", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$rhs74" } := rfl
theorem decl33 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$shortCircuitLeft75")) = some { name := "$shortCircuitLeft75", ty := Ty.bool, root := "$shortCircuitLeft75" } := rfl
theorem decl34 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$shortCircuitResult76")) = some { name := "$shortCircuitResult76", ty := Ty.bool, root := "$shortCircuitResult76" } := rfl
theorem decl35 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$index77")) = some { name := "$index77", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$index77" } := rfl
theorem decl36 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$loadField78")) = some { name := "$loadField78", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$loadField78" } := rfl
theorem decl37 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$eagerPredicateArgument79")) = some { name := "$eagerPredicateArgument79", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$eagerPredicateArgument79" } := rfl
theorem decl38 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$equalityLeft80")) = some { name := "$equalityLeft80", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$equalityLeft80" } := rfl
theorem decl39 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$equalityRight81")) = some { name := "$equalityRight81", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$equalityRight81" } := rfl
theorem decl40 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$shortCircuitLeft82")) = some { name := "$shortCircuitLeft82", ty := Ty.bool, root := "$shortCircuitLeft82" } := rfl
theorem decl41 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$shortCircuitResult83")) = some { name := "$shortCircuitResult83", ty := Ty.bool, root := "$shortCircuitResult83" } := rfl
theorem decl42 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$equalityLeft84")) = some { name := "$equalityLeft84", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$equalityLeft84" } := rfl
theorem decl43 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$equalityRight85")) = some { name := "$equalityRight85", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$equalityRight85" } := rfl
theorem decl44 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$index86")) = some { name := "$index86", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$index86" } := rfl
theorem decl45 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$loadField87")) = some { name := "$loadField87", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$loadField87" } := rfl
theorem decl46 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$equalityLeft88")) = some { name := "$equalityLeft88", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$equalityLeft88" } := rfl
theorem decl47 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$equalityRight89")) = some { name := "$equalityRight89", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$equalityRight89" } := rfl
theorem decl48 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$assignmentRhs90")) = some { name := "$assignmentRhs90", ty := Ty.bool, root := "$assignmentRhs90" } := rfl
theorem decl49 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$compoundPlace91")) = some { name := "$compoundPlace91", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$compoundPlace91" } := rfl
theorem decl50 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$assignmentRhs92")) = some { name := "$assignmentRhs92", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$assignmentRhs92" } := rfl
theorem decl51 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$equalityLeft93")) = some { name := "$equalityLeft93", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$equalityLeft93" } := rfl
theorem decl52 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$equalityRight94")) = some { name := "$equalityRight94", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$equalityRight94" } := rfl
theorem decl53 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$shortCircuitLeft95")) = some { name := "$shortCircuitLeft95", ty := Ty.bool, root := "$shortCircuitLeft95" } := rfl
theorem decl54 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$shortCircuitResult96")) = some { name := "$shortCircuitResult96", ty := Ty.bool, root := "$shortCircuitResult96" } := rfl
theorem decl55 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$index97")) = some { name := "$index97", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$index97" } := rfl
theorem decl56 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$loadField98")) = some { name := "$loadField98", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$loadField98" } := rfl
theorem decl57 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$equalityLeft99")) = some { name := "$equalityLeft99", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$equalityLeft99" } := rfl
theorem decl58 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$equalityRight100")) = some { name := "$equalityRight100", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$equalityRight100" } := rfl
theorem decl59 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$shortCircuitLeft101")) = some { name := "$shortCircuitLeft101", ty := Ty.bool, root := "$shortCircuitLeft101" } := rfl
theorem decl60 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$shortCircuitResult102")) = some { name := "$shortCircuitResult102", ty := Ty.bool, root := "$shortCircuitResult102" } := rfl
theorem decl61 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$lhs103")) = some { name := "$lhs103", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$lhs103" } := rfl
theorem decl62 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$rhs104")) = some { name := "$rhs104", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$rhs104" } := rfl
theorem decl63 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$callArgument105")) = some { name := "$callArgument105", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$callArgument105" } := rfl
theorem decl64 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$callResult106")) = some { name := "$callResult106", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$callResult106" } := rfl
theorem decl65 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$equalityLeft107")) = some { name := "$equalityLeft107", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$equalityLeft107" } := rfl
theorem decl66 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$equalityRight108")) = some { name := "$equalityRight108", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$equalityRight108" } := rfl
theorem decl67 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$assignmentRhs109")) = some { name := "$assignmentRhs109", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$assignmentRhs109" } := rfl
theorem decl68 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "s@5117.base")) = some { name := "s@5117.base", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "s@5117" } := rfl
theorem decl69 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$lhs110")) = some { name := "$lhs110", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$lhs110" } := rfl
theorem decl70 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$rhs111")) = some { name := "$rhs111", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$rhs111" } := rfl
theorem decl71 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$initializer112")) = some { name := "$initializer112", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$initializer112" } := rfl
theorem decl72 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$lhs46")) = some { name := "$lhs46", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$lhs46" } := rfl
theorem decl73 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$rhs47")) = some { name := "$rhs47", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$rhs47" } := rfl
end Validator.Showcase.FragmentV1.Lexer.RootPhysical
