import CheckCost
import Lean

open Lean Meta
set_option maxRecDepth 32768
set_option maxHeartbeats 16000000

-- [observed] Exact expression comparison includes every binder and constant.
run_meta do
  let mut constants : Std.HashMap String ConstantInfo := {}
  for (n, ci) in (← getEnv).constants.map₁.toList do
    constants := constants.insert n.toString ci
  unless (constants["Lz4W.Paths.E.word0"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word0"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word0"
  unless (constants["Lz4W.Paths.E.word1"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word1"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word1"
  unless (constants["Lz4W.Paths.E.word2"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word2"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word2"
  unless (constants["Lz4W.Paths.E.word3"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word3"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word3"
  unless (constants["Lz4W.Paths.E.word4"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word4"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word4"
  unless (constants["Lz4W.Paths.E.word5"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word5"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word5"
  unless (constants["Lz4W.Paths.E.word6"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word6"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word6"
  unless (constants["Lz4W.Paths.E.word7"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word7"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word7"
  unless (constants["Lz4W.Paths.E.word8"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word8"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word8"
  unless (constants["Lz4W.Paths.E.word9"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word9"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word9"
  unless (constants["Lz4W.Paths.E.word10"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word10"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word10"
  unless (constants["Lz4W.Paths.E.word11"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word11"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word11"
  unless (constants["Lz4W.Paths.E.word12"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word12"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word12"
  unless (constants["Lz4W.Paths.E.word13"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word13"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word13"
  unless (constants["Lz4W.Paths.E.word14"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word14"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word14"
  unless (constants["Lz4W.Paths.E.word15"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word15"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word15"
  unless (constants["Lz4W.Paths.E.word16"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word16"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word16"
  unless (constants["Lz4W.Paths.E.word17"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word17"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word17"
  unless (constants["Lz4W.Paths.E.word18"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word18"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word18"
  unless (constants["Lz4W.Paths.E.word19"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word19"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word19"
  unless (constants["Lz4W.Paths.E.word20"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word20"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word20"
  unless (constants["Lz4W.Paths.E.word21"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word21"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word21"
  unless (constants["Lz4W.Paths.E.word22"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word22"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word22"
  unless (constants["Lz4W.Paths.E.word23"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word23"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word23"
  unless (constants["Lz4W.Paths.E.word24"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word24"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word24"
  unless (constants["Lz4W.Paths.E.word25"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word25"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word25"
  unless (constants["Lz4W.Paths.E.word64"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word64"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word64"
  unless (constants["Lz4W.Paths.E.word65"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word65"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word65"
  unless (constants["Lz4W.Paths.E.word66"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word66"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word66"
  unless (constants["Lz4W.Paths.E.word67"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word67"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word67"
  unless (constants["Lz4W.Paths.E.word68"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word68"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word68"
  unless (constants["Lz4W.Paths.E.word69"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word69"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word69"
  unless (constants["Lz4W.Paths.E.word234"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word234"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word234"
  unless (constants["Lz4W.Paths.E.word235"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word235"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word235"
  unless (constants["Lz4W.Paths.E.word245"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word245"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word245"
  unless (constants["Lz4W.Paths.E.word246"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word246"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word246"
  unless (constants["Lz4W.Paths.E.word247"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word247"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word247"
  unless (constants["Lz4W.Paths.E.word248"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word248"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word248"
  unless (constants["Lz4W.Paths.E.word249"]!).type == (constants["CheckCost.Lz4.ArrayFacts.EWords.word249"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.EWords.word249"
  unless (constants["Lz4W.Paths.L.word_64"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_64"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_64"
  unless (constants["Lz4W.Paths.L.word_65"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_65"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_65"
  unless (constants["Lz4W.Paths.L.word_66"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_66"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_66"
  unless (constants["Lz4W.Paths.L.word_67"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_67"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_67"
  unless (constants["Lz4W.Paths.L.word_68"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_68"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_68"
  unless (constants["Lz4W.Paths.L.word_69"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_69"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_69"
  unless (constants["Lz4W.Paths.L.word_70"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_70"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_70"
  unless (constants["Lz4W.Paths.L.word_71"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_71"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_71"
  unless (constants["Lz4W.Paths.L.word_72"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_72"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_72"
  unless (constants["Lz4W.Paths.L.word_73"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_73"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_73"
  unless (constants["Lz4W.Paths.L.word_74"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_74"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_74"
  unless (constants["Lz4W.Paths.L.word_75"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_75"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_75"
  unless (constants["Lz4W.Paths.L.word_76"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_76"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_76"
  unless (constants["Lz4W.Paths.L.word_77"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_77"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_77"
  unless (constants["Lz4W.Paths.L.word_78"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_78"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_78"
  unless (constants["Lz4W.Paths.L.word_79"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_79"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_79"
  unless (constants["Lz4W.Paths.L.word_80"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_80"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_80"
  unless (constants["Lz4W.Paths.L.word_81"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_81"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_81"
  unless (constants["Lz4W.Paths.L.word_82"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_82"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_82"
  unless (constants["Lz4W.Paths.L.word_83"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_83"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_83"
  unless (constants["Lz4W.Paths.L.word_84"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_84"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_84"
  unless (constants["Lz4W.Paths.L.word_85"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_85"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_85"
  unless (constants["Lz4W.Paths.L.word_86"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_86"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_86"
  unless (constants["Lz4W.Paths.L.word_87"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_87"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_87"
  unless (constants["Lz4W.Paths.L.word_88"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_88"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_88"
  unless (constants["Lz4W.Paths.L.word_89"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_89"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_89"
  unless (constants["Lz4W.Paths.L.word_90"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_90"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_90"
  unless (constants["Lz4W.Paths.L.word_91"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_91"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_91"
  unless (constants["Lz4W.Paths.L.word_92"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_92"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_92"
  unless (constants["Lz4W.Paths.L.word_93"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_93"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_93"
  unless (constants["Lz4W.Paths.L.word_94"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_94"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_94"
  unless (constants["Lz4W.Paths.L.word_95"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_95"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_95"
  unless (constants["Lz4W.Paths.L.word_96"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_96"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_96"
  unless (constants["Lz4W.Paths.L.word_97"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_97"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_97"
  unless (constants["Lz4W.Paths.L.word_98"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_98"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_98"
  unless (constants["Lz4W.Paths.L.word_99"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_99"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_99"
  unless (constants["Lz4W.Paths.L.word_100"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_100"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_100"
  unless (constants["Lz4W.Paths.L.word_101"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_101"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_101"
  unless (constants["Lz4W.Paths.L.word_102"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_102"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_102"
  unless (constants["Lz4W.Paths.L.word_103"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_103"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_103"
  unless (constants["Lz4W.Paths.L.word_104"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_104"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_104"
  unless (constants["Lz4W.Paths.L.word_105"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_105"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_105"
  unless (constants["Lz4W.Paths.L.word_106"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_106"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_106"
  unless (constants["Lz4W.Paths.L.word_107"]!).type == (constants["CheckCost.Lz4.ArrayFacts.LWords.word_107"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.LWords.word_107"
  unless (constants["Lz4W.Paths.O.input_listed"]!).type == (constants["CheckCost.Lz4.ArrayFacts.OWords.input_listed"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.OWords.input_listed"
  unless (constants["Lz4W.Paths.O.offset_listed"]!).type == (constants["CheckCost.Lz4.ArrayFacts.OWords.offset_listed"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.OWords.offset_listed"
  unless (constants["Lz4W.Paths.O.depart_listed"]!).type == (constants["CheckCost.Lz4.ArrayFacts.OWords.depart_listed"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.OWords.depart_listed"
  unless (constants["Lz4W.Paths.O.short_listed"]!).type == (constants["CheckCost.Lz4.ArrayFacts.OWords.short_listed"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.OWords.short_listed"
  unless (constants["Lz4W.Paths.O.capacity_listed"]!).type == (constants["CheckCost.Lz4.ArrayFacts.OWords.capacity_listed"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.OWords.capacity_listed"
  unless (constants["_private.Lz4W.Paths.PWords.0.Lz4W.Paths.P.pwords_checked"]!).type == (constants["CheckCost.Lz4.ArrayFacts.PWords.pwords_checked"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.PWords.pwords_checked"
  unless (constants["Lz4W.Paths.R.end_cmp_word"]!).type == (constants["CheckCost.Lz4.ArrayFacts.RWords.end_cmp_word"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.RWords.end_cmp_word"
  unless (constants["Lz4W.Paths.R.end_branch_word"]!).type == (constants["CheckCost.Lz4.ArrayFacts.RWords.end_branch_word"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.RWords.end_branch_word"
  unless (constants["Lz4W.Paths.R.lit_cmp_word"]!).type == (constants["CheckCost.Lz4.ArrayFacts.RWords.lit_cmp_word"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.RWords.lit_cmp_word"
  unless (constants["Lz4W.Paths.R.lit_branch_word"]!).type == (constants["CheckCost.Lz4.ArrayFacts.RWords.lit_branch_word"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.RWords.lit_branch_word"
  unless (constants["Lz4W.Paths.R.dist_sub_word"]!).type == (constants["CheckCost.Lz4.ArrayFacts.RWords.dist_sub_word"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.RWords.dist_sub_word"
  unless (constants["Lz4W.Paths.R.dist_cmp_word"]!).type == (constants["CheckCost.Lz4.ArrayFacts.RWords.dist_cmp_word"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.RWords.dist_cmp_word"
  unless (constants["Lz4W.Paths.R.dist_branch_word"]!).type == (constants["CheckCost.Lz4.ArrayFacts.RWords.dist_branch_word"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.RWords.dist_branch_word"
  unless (constants["Lz4W.Paths.S.instr_26"]!).type == (constants["CheckCost.Lz4.ArrayFacts.SInstructions.instr_26"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.SInstructions.instr_26"
  unless (constants["Lz4W.Paths.S.instr_27"]!).type == (constants["CheckCost.Lz4.ArrayFacts.SInstructions.instr_27"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.SInstructions.instr_27"
  unless (constants["Lz4W.Paths.S.instr_28"]!).type == (constants["CheckCost.Lz4.ArrayFacts.SInstructions.instr_28"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.SInstructions.instr_28"
  unless (constants["Lz4W.Paths.S.instr_29"]!).type == (constants["CheckCost.Lz4.ArrayFacts.SInstructions.instr_29"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.SInstructions.instr_29"
  unless (constants["Lz4W.Paths.S.instr_30"]!).type == (constants["CheckCost.Lz4.ArrayFacts.SInstructions.instr_30"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.SInstructions.instr_30"
  unless (constants["Lz4W.Paths.S.instr_31"]!).type == (constants["CheckCost.Lz4.ArrayFacts.SInstructions.instr_31"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.SInstructions.instr_31"
  unless (constants["Lz4W.Paths.S.instr_32"]!).type == (constants["CheckCost.Lz4.ArrayFacts.SInstructions.instr_32"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.SInstructions.instr_32"
  unless (constants["Lz4W.Paths.S.instr_33"]!).type == (constants["CheckCost.Lz4.ArrayFacts.SInstructions.instr_33"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.SInstructions.instr_33"
  unless (constants["Lz4W.Paths.S.instr_34"]!).type == (constants["CheckCost.Lz4.ArrayFacts.SInstructions.instr_34"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.SInstructions.instr_34"
  unless (constants["Lz4W.Paths.S.instr_35"]!).type == (constants["CheckCost.Lz4.ArrayFacts.SInstructions.instr_35"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.SInstructions.instr_35"
  unless (constants["Lz4W.Paths.S.instr_36"]!).type == (constants["CheckCost.Lz4.ArrayFacts.SInstructions.instr_36"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.SInstructions.instr_36"
  unless (constants["Lz4W.Paths.S.instr_37"]!).type == (constants["CheckCost.Lz4.ArrayFacts.SInstructions.instr_37"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.SInstructions.instr_37"
  unless (constants["Lz4W.Paths.S.instr_38"]!).type == (constants["CheckCost.Lz4.ArrayFacts.SInstructions.instr_38"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.SInstructions.instr_38"
  unless (constants["Lz4W.Paths.S.instr_39"]!).type == (constants["CheckCost.Lz4.ArrayFacts.SInstructions.instr_39"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.SInstructions.instr_39"
  unless (constants["Lz4W.Paths.S.instr_40"]!).type == (constants["CheckCost.Lz4.ArrayFacts.SInstructions.instr_40"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.SInstructions.instr_40"
  unless (constants["Lz4W.Paths.S.instr_41"]!).type == (constants["CheckCost.Lz4.ArrayFacts.SInstructions.instr_41"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.SInstructions.instr_41"
  unless (constants["Lz4W.Paths.S.instr_42"]!).type == (constants["CheckCost.Lz4.ArrayFacts.SInstructions.instr_42"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.SInstructions.instr_42"
  unless (constants["Lz4W.Paths.S.instr_43"]!).type == (constants["CheckCost.Lz4.ArrayFacts.SInstructions.instr_43"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.SInstructions.instr_43"
  unless (constants["Lz4W.Paths.S.instr_44"]!).type == (constants["CheckCost.Lz4.ArrayFacts.SInstructions.instr_44"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.SInstructions.instr_44"
  unless (constants["Lz4W.Paths.S.instr_45"]!).type == (constants["CheckCost.Lz4.ArrayFacts.SInstructions.instr_45"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.SInstructions.instr_45"
  unless (constants["Lz4W.Paths.S.instr_46"]!).type == (constants["CheckCost.Lz4.ArrayFacts.SInstructions.instr_46"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.SInstructions.instr_46"
  unless (constants["Lz4W.Paths.S.instr_47"]!).type == (constants["CheckCost.Lz4.ArrayFacts.SInstructions.instr_47"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.SInstructions.instr_47"
  unless (constants["Lz4W.Paths.S.instr_48"]!).type == (constants["CheckCost.Lz4.ArrayFacts.SInstructions.instr_48"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.SInstructions.instr_48"
  unless (constants["Lz4W.Paths.S.instr_49"]!).type == (constants["CheckCost.Lz4.ArrayFacts.SInstructions.instr_49"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.SInstructions.instr_49"
  unless (constants["Lz4W.Paths.S.instr_50"]!).type == (constants["CheckCost.Lz4.ArrayFacts.SInstructions.instr_50"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.SInstructions.instr_50"
  unless (constants["Lz4W.Paths.S.instr_51"]!).type == (constants["CheckCost.Lz4.ArrayFacts.SInstructions.instr_51"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.SInstructions.instr_51"
  unless (constants["Lz4W.Machine.fail_word"]!).type == (constants["CheckCost.Lz4.ArrayFacts.Refusal.fail_word"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.Refusal.fail_word"
  unless (constants["Lz4W.Machine.fail_ret_word"]!).type == (constants["CheckCost.Lz4.ArrayFacts.Refusal.fail_ret_word"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.Refusal.fail_ret_word"
  unless (constants["Lz4W.Paths.R.success_word"]!).type == (constants["CheckCost.Lz4.ArrayFacts.RFinal.success_word"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.RFinal.success_word"
  unless (constants["Lz4W.Paths.R.success_ret_word"]!).type == (constants["CheckCost.Lz4.ArrayFacts.RFinal.success_ret_word"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.RFinal.success_ret_word"
  unless (constants["Lz4W.Paths.T.ops_word"]!).type == (constants["CheckCost.Lz4.ArrayFacts.TMachine.ops_word"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.TMachine.ops_word"
  unless (constants["Lz4W.Paths.W.code_word"]!).type == (constants["CheckCost.Lz4.ArrayFacts.WMachine.code_word"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.WMachine.code_word"
  unless (constants["Lz4W.Paths.X.xInstr_word"]!).type == (constants["CheckCost.Lz4.ArrayFacts.XTrace.xInstr_word"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.XTrace.xInstr_word"
  unless (constants["Lz4W.Paths.E.word0"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word0"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word0"
  unless (constants["Lz4W.Paths.E.word1"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word1"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word1"
  unless (constants["Lz4W.Paths.E.word2"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word2"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word2"
  unless (constants["Lz4W.Paths.E.word3"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word3"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word3"
  unless (constants["Lz4W.Paths.E.word4"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word4"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word4"
  unless (constants["Lz4W.Paths.E.word5"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word5"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word5"
  unless (constants["Lz4W.Paths.E.word6"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word6"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word6"
  unless (constants["Lz4W.Paths.E.word7"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word7"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word7"
  unless (constants["Lz4W.Paths.E.word8"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word8"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word8"
  unless (constants["Lz4W.Paths.E.word9"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word9"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word9"
  unless (constants["Lz4W.Paths.E.word10"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word10"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word10"
  unless (constants["Lz4W.Paths.E.word11"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word11"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word11"
  unless (constants["Lz4W.Paths.E.word12"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word12"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word12"
  unless (constants["Lz4W.Paths.E.word13"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word13"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word13"
  unless (constants["Lz4W.Paths.E.word14"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word14"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word14"
  unless (constants["Lz4W.Paths.E.word15"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word15"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word15"
  unless (constants["Lz4W.Paths.E.word16"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word16"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word16"
  unless (constants["Lz4W.Paths.E.word17"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word17"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word17"
  unless (constants["Lz4W.Paths.E.word18"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word18"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word18"
  unless (constants["Lz4W.Paths.E.word19"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word19"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word19"
  unless (constants["Lz4W.Paths.E.word20"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word20"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word20"
  unless (constants["Lz4W.Paths.E.word21"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word21"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word21"
  unless (constants["Lz4W.Paths.E.word22"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word22"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word22"
  unless (constants["Lz4W.Paths.E.word23"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word23"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word23"
  unless (constants["Lz4W.Paths.E.word24"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word24"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word24"
  unless (constants["Lz4W.Paths.E.word25"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word25"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word25"
  unless (constants["Lz4W.Paths.E.word64"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word64"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word64"
  unless (constants["Lz4W.Paths.E.word65"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word65"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word65"
  unless (constants["Lz4W.Paths.E.word66"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word66"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word66"
  unless (constants["Lz4W.Paths.E.word67"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word67"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word67"
  unless (constants["Lz4W.Paths.E.word68"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word68"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word68"
  unless (constants["Lz4W.Paths.E.word69"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word69"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word69"
  unless (constants["Lz4W.Paths.E.word234"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word234"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word234"
  unless (constants["Lz4W.Paths.E.word235"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word235"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word235"
  unless (constants["Lz4W.Paths.E.word245"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word245"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word245"
  unless (constants["Lz4W.Paths.E.word246"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word246"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word246"
  unless (constants["Lz4W.Paths.E.word247"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word247"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word247"
  unless (constants["Lz4W.Paths.E.word248"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word248"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word248"
  unless (constants["Lz4W.Paths.E.word249"]!).type == (constants["CheckCost.Lz4.TreeFacts.EWords.word249"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.EWords.word249"
  unless (constants["Lz4W.Paths.L.word_64"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_64"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_64"
  unless (constants["Lz4W.Paths.L.word_65"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_65"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_65"
  unless (constants["Lz4W.Paths.L.word_66"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_66"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_66"
  unless (constants["Lz4W.Paths.L.word_67"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_67"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_67"
  unless (constants["Lz4W.Paths.L.word_68"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_68"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_68"
  unless (constants["Lz4W.Paths.L.word_69"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_69"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_69"
  unless (constants["Lz4W.Paths.L.word_70"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_70"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_70"
  unless (constants["Lz4W.Paths.L.word_71"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_71"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_71"
  unless (constants["Lz4W.Paths.L.word_72"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_72"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_72"
  unless (constants["Lz4W.Paths.L.word_73"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_73"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_73"
  unless (constants["Lz4W.Paths.L.word_74"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_74"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_74"
  unless (constants["Lz4W.Paths.L.word_75"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_75"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_75"
  unless (constants["Lz4W.Paths.L.word_76"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_76"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_76"
  unless (constants["Lz4W.Paths.L.word_77"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_77"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_77"
  unless (constants["Lz4W.Paths.L.word_78"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_78"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_78"
  unless (constants["Lz4W.Paths.L.word_79"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_79"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_79"
  unless (constants["Lz4W.Paths.L.word_80"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_80"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_80"
  unless (constants["Lz4W.Paths.L.word_81"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_81"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_81"
  unless (constants["Lz4W.Paths.L.word_82"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_82"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_82"
  unless (constants["Lz4W.Paths.L.word_83"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_83"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_83"
  unless (constants["Lz4W.Paths.L.word_84"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_84"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_84"
  unless (constants["Lz4W.Paths.L.word_85"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_85"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_85"
  unless (constants["Lz4W.Paths.L.word_86"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_86"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_86"
  unless (constants["Lz4W.Paths.L.word_87"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_87"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_87"
  unless (constants["Lz4W.Paths.L.word_88"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_88"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_88"
  unless (constants["Lz4W.Paths.L.word_89"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_89"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_89"
  unless (constants["Lz4W.Paths.L.word_90"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_90"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_90"
  unless (constants["Lz4W.Paths.L.word_91"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_91"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_91"
  unless (constants["Lz4W.Paths.L.word_92"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_92"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_92"
  unless (constants["Lz4W.Paths.L.word_93"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_93"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_93"
  unless (constants["Lz4W.Paths.L.word_94"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_94"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_94"
  unless (constants["Lz4W.Paths.L.word_95"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_95"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_95"
  unless (constants["Lz4W.Paths.L.word_96"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_96"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_96"
  unless (constants["Lz4W.Paths.L.word_97"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_97"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_97"
  unless (constants["Lz4W.Paths.L.word_98"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_98"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_98"
  unless (constants["Lz4W.Paths.L.word_99"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_99"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_99"
  unless (constants["Lz4W.Paths.L.word_100"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_100"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_100"
  unless (constants["Lz4W.Paths.L.word_101"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_101"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_101"
  unless (constants["Lz4W.Paths.L.word_102"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_102"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_102"
  unless (constants["Lz4W.Paths.L.word_103"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_103"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_103"
  unless (constants["Lz4W.Paths.L.word_104"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_104"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_104"
  unless (constants["Lz4W.Paths.L.word_105"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_105"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_105"
  unless (constants["Lz4W.Paths.L.word_106"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_106"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_106"
  unless (constants["Lz4W.Paths.L.word_107"]!).type == (constants["CheckCost.Lz4.TreeFacts.LWords.word_107"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.LWords.word_107"
  unless (constants["Lz4W.Paths.O.input_listed"]!).type == (constants["CheckCost.Lz4.TreeFacts.OWords.input_listed"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.OWords.input_listed"
  unless (constants["Lz4W.Paths.O.offset_listed"]!).type == (constants["CheckCost.Lz4.TreeFacts.OWords.offset_listed"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.OWords.offset_listed"
  unless (constants["Lz4W.Paths.O.depart_listed"]!).type == (constants["CheckCost.Lz4.TreeFacts.OWords.depart_listed"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.OWords.depart_listed"
  unless (constants["Lz4W.Paths.O.short_listed"]!).type == (constants["CheckCost.Lz4.TreeFacts.OWords.short_listed"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.OWords.short_listed"
  unless (constants["Lz4W.Paths.O.capacity_listed"]!).type == (constants["CheckCost.Lz4.TreeFacts.OWords.capacity_listed"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.OWords.capacity_listed"
  unless (constants["_private.Lz4W.Paths.PWords.0.Lz4W.Paths.P.pwords_checked"]!).type == (constants["CheckCost.Lz4.TreeFacts.PWords.pwords_checked"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.PWords.pwords_checked"
  unless (constants["Lz4W.Paths.R.end_cmp_word"]!).type == (constants["CheckCost.Lz4.TreeFacts.RWords.end_cmp_word"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.RWords.end_cmp_word"
  unless (constants["Lz4W.Paths.R.end_branch_word"]!).type == (constants["CheckCost.Lz4.TreeFacts.RWords.end_branch_word"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.RWords.end_branch_word"
  unless (constants["Lz4W.Paths.R.lit_cmp_word"]!).type == (constants["CheckCost.Lz4.TreeFacts.RWords.lit_cmp_word"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.RWords.lit_cmp_word"
  unless (constants["Lz4W.Paths.R.lit_branch_word"]!).type == (constants["CheckCost.Lz4.TreeFacts.RWords.lit_branch_word"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.RWords.lit_branch_word"
  unless (constants["Lz4W.Paths.R.dist_sub_word"]!).type == (constants["CheckCost.Lz4.TreeFacts.RWords.dist_sub_word"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.RWords.dist_sub_word"
  unless (constants["Lz4W.Paths.R.dist_cmp_word"]!).type == (constants["CheckCost.Lz4.TreeFacts.RWords.dist_cmp_word"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.RWords.dist_cmp_word"
  unless (constants["Lz4W.Paths.R.dist_branch_word"]!).type == (constants["CheckCost.Lz4.TreeFacts.RWords.dist_branch_word"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.RWords.dist_branch_word"
  unless (constants["Lz4W.Paths.S.instr_26"]!).type == (constants["CheckCost.Lz4.TreeFacts.SInstructions.instr_26"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.SInstructions.instr_26"
  unless (constants["Lz4W.Paths.S.instr_27"]!).type == (constants["CheckCost.Lz4.TreeFacts.SInstructions.instr_27"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.SInstructions.instr_27"
  unless (constants["Lz4W.Paths.S.instr_28"]!).type == (constants["CheckCost.Lz4.TreeFacts.SInstructions.instr_28"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.SInstructions.instr_28"
  unless (constants["Lz4W.Paths.S.instr_29"]!).type == (constants["CheckCost.Lz4.TreeFacts.SInstructions.instr_29"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.SInstructions.instr_29"
  unless (constants["Lz4W.Paths.S.instr_30"]!).type == (constants["CheckCost.Lz4.TreeFacts.SInstructions.instr_30"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.SInstructions.instr_30"
  unless (constants["Lz4W.Paths.S.instr_31"]!).type == (constants["CheckCost.Lz4.TreeFacts.SInstructions.instr_31"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.SInstructions.instr_31"
  unless (constants["Lz4W.Paths.S.instr_32"]!).type == (constants["CheckCost.Lz4.TreeFacts.SInstructions.instr_32"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.SInstructions.instr_32"
  unless (constants["Lz4W.Paths.S.instr_33"]!).type == (constants["CheckCost.Lz4.TreeFacts.SInstructions.instr_33"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.SInstructions.instr_33"
  unless (constants["Lz4W.Paths.S.instr_34"]!).type == (constants["CheckCost.Lz4.TreeFacts.SInstructions.instr_34"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.SInstructions.instr_34"
  unless (constants["Lz4W.Paths.S.instr_35"]!).type == (constants["CheckCost.Lz4.TreeFacts.SInstructions.instr_35"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.SInstructions.instr_35"
  unless (constants["Lz4W.Paths.S.instr_36"]!).type == (constants["CheckCost.Lz4.TreeFacts.SInstructions.instr_36"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.SInstructions.instr_36"
  unless (constants["Lz4W.Paths.S.instr_37"]!).type == (constants["CheckCost.Lz4.TreeFacts.SInstructions.instr_37"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.SInstructions.instr_37"
  unless (constants["Lz4W.Paths.S.instr_38"]!).type == (constants["CheckCost.Lz4.TreeFacts.SInstructions.instr_38"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.SInstructions.instr_38"
  unless (constants["Lz4W.Paths.S.instr_39"]!).type == (constants["CheckCost.Lz4.TreeFacts.SInstructions.instr_39"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.SInstructions.instr_39"
  unless (constants["Lz4W.Paths.S.instr_40"]!).type == (constants["CheckCost.Lz4.TreeFacts.SInstructions.instr_40"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.SInstructions.instr_40"
  unless (constants["Lz4W.Paths.S.instr_41"]!).type == (constants["CheckCost.Lz4.TreeFacts.SInstructions.instr_41"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.SInstructions.instr_41"
  unless (constants["Lz4W.Paths.S.instr_42"]!).type == (constants["CheckCost.Lz4.TreeFacts.SInstructions.instr_42"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.SInstructions.instr_42"
  unless (constants["Lz4W.Paths.S.instr_43"]!).type == (constants["CheckCost.Lz4.TreeFacts.SInstructions.instr_43"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.SInstructions.instr_43"
  unless (constants["Lz4W.Paths.S.instr_44"]!).type == (constants["CheckCost.Lz4.TreeFacts.SInstructions.instr_44"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.SInstructions.instr_44"
  unless (constants["Lz4W.Paths.S.instr_45"]!).type == (constants["CheckCost.Lz4.TreeFacts.SInstructions.instr_45"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.SInstructions.instr_45"
  unless (constants["Lz4W.Paths.S.instr_46"]!).type == (constants["CheckCost.Lz4.TreeFacts.SInstructions.instr_46"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.SInstructions.instr_46"
  unless (constants["Lz4W.Paths.S.instr_47"]!).type == (constants["CheckCost.Lz4.TreeFacts.SInstructions.instr_47"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.SInstructions.instr_47"
  unless (constants["Lz4W.Paths.S.instr_48"]!).type == (constants["CheckCost.Lz4.TreeFacts.SInstructions.instr_48"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.SInstructions.instr_48"
  unless (constants["Lz4W.Paths.S.instr_49"]!).type == (constants["CheckCost.Lz4.TreeFacts.SInstructions.instr_49"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.SInstructions.instr_49"
  unless (constants["Lz4W.Paths.S.instr_50"]!).type == (constants["CheckCost.Lz4.TreeFacts.SInstructions.instr_50"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.SInstructions.instr_50"
  unless (constants["Lz4W.Paths.S.instr_51"]!).type == (constants["CheckCost.Lz4.TreeFacts.SInstructions.instr_51"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.SInstructions.instr_51"
  unless (constants["Lz4W.Machine.fail_word"]!).type == (constants["CheckCost.Lz4.TreeFacts.Refusal.fail_word"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.Refusal.fail_word"
  unless (constants["Lz4W.Machine.fail_ret_word"]!).type == (constants["CheckCost.Lz4.TreeFacts.Refusal.fail_ret_word"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.Refusal.fail_ret_word"
  unless (constants["Lz4W.Paths.R.success_word"]!).type == (constants["CheckCost.Lz4.TreeFacts.RFinal.success_word"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.RFinal.success_word"
  unless (constants["Lz4W.Paths.R.success_ret_word"]!).type == (constants["CheckCost.Lz4.TreeFacts.RFinal.success_ret_word"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.RFinal.success_ret_word"
  unless (constants["Lz4W.Paths.T.ops_word"]!).type == (constants["CheckCost.Lz4.TreeFacts.TMachine.ops_word"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.TMachine.ops_word"
  unless (constants["Lz4W.Paths.W.code_word"]!).type == (constants["CheckCost.Lz4.TreeFacts.WMachine.code_word"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.WMachine.code_word"
  unless (constants["Lz4W.Paths.X.xInstr_word"]!).type == (constants["CheckCost.Lz4.TreeFacts.XTrace.xInstr_word"]!).type do
    throwError "statement differs: CheckCost.Lz4.TreeFacts.XTrace.xInstr_word"
  unless (constants["Lz4W.Image.decodes"]!).type == (constants["CheckCost.Lz4.ArrayFacts.Image.decodes"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.Image.decodes"
  unless (constants["Lz4W.Image.size_instructions"]!).type == (constants["CheckCost.Lz4.ArrayFacts.Image.size_instructions"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.Image.size_instructions"
  unless (constants["Lz4W.image_static"]!).type == (constants["CheckCost.Lz4.ArrayFacts.Static.image_static"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.Static.image_static"
  unless (constants["Lz4W.Machine.image_footprint_form"]!).type == (constants["CheckCost.Lz4.ArrayFacts.Footprint.image_footprint_form"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.Footprint.image_footprint_form"
  unless (constants["Lz4W.Machine.image_formABI"]!).type == (constants["CheckCost.Lz4.ArrayFacts.ABI.image_formABI"]!).type do
    throwError "statement differs: CheckCost.Lz4.ArrayFacts.ABI.image_formABI"
  logInfo "exact statement expression matches: 263"
