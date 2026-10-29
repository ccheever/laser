import STune.Image
import SPromote.DecodeSound

-- @ref LLP 0002.003#34-producers — bounded kernel re-derivation of literal facts.
namespace STune.DecodeFacts
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem word_count : tunedImage.words.length = 6105 := by decide +kernel
theorem instruction_count : tunedImage.intentions.length = 4419 := by decide +kernel
theorem block000 : decodePrefix
    (bundle.words[0]'(by decide +kernel)).toList
    (bundle.code[0]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block001 : decodePrefix
    (bundle.words[1]'(by decide +kernel)).toList
    (bundle.code[1]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block002 : decodePrefix
    (bundle.words[2]'(by decide +kernel)).toList
    (bundle.code[2]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block003 : decodePrefix
    (bundle.words[3]'(by decide +kernel)).toList
    (bundle.code[3]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block004 : decodePrefix
    (bundle.words[4]'(by decide +kernel)).toList
    (bundle.code[4]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block005 : decodePrefix
    (bundle.words[5]'(by decide +kernel)).toList
    (bundle.code[5]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block006 : decodePrefix
    (bundle.words[6]'(by decide +kernel)).toList
    (bundle.code[6]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block007 : decodePrefix
    (bundle.words[7]'(by decide +kernel)).toList
    (bundle.code[7]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block008 : decodePrefix
    (bundle.words[8]'(by decide +kernel)).toList
    (bundle.code[8]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block009 : decodePrefix
    (bundle.words[9]'(by decide +kernel)).toList
    (bundle.code[9]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block010 : decodePrefix
    (bundle.words[10]'(by decide +kernel)).toList
    (bundle.code[10]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block011 : decodePrefix
    (bundle.words[11]'(by decide +kernel)).toList
    (bundle.code[11]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block012 : decodePrefix
    (bundle.words[12]'(by decide +kernel)).toList
    (bundle.code[12]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block013 : decodePrefix
    (bundle.words[13]'(by decide +kernel)).toList
    (bundle.code[13]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block014 : decodePrefix
    (bundle.words[14]'(by decide +kernel)).toList
    (bundle.code[14]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block015 : decodePrefix
    (bundle.words[15]'(by decide +kernel)).toList
    (bundle.code[15]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block016 : decodePrefix
    (bundle.words[16]'(by decide +kernel)).toList
    (bundle.code[16]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block017 : decodePrefix
    (bundle.words[17]'(by decide +kernel)).toList
    (bundle.code[17]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block018 : decodePrefix
    (bundle.words[18]'(by decide +kernel)).toList
    (bundle.code[18]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block019 : decodePrefix
    (bundle.words[19]'(by decide +kernel)).toList
    (bundle.code[19]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block020 : decodePrefix
    (bundle.words[20]'(by decide +kernel)).toList
    (bundle.code[20]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block021 : decodePrefix
    (bundle.words[21]'(by decide +kernel)).toList
    (bundle.code[21]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block022 : decodePrefix
    (bundle.words[22]'(by decide +kernel)).toList
    (bundle.code[22]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block023 : decodePrefix
    (bundle.words[23]'(by decide +kernel)).toList
    (bundle.code[23]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block024 : decodePrefix
    (bundle.words[24]'(by decide +kernel)).toList
    (bundle.code[24]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block025 : decodePrefix
    (bundle.words[25]'(by decide +kernel)).toList
    (bundle.code[25]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block026 : decodePrefix
    (bundle.words[26]'(by decide +kernel)).toList
    (bundle.code[26]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block027 : decodePrefix
    (bundle.words[27]'(by decide +kernel)).toList
    (bundle.code[27]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block028 : decodePrefix
    (bundle.words[28]'(by decide +kernel)).toList
    (bundle.code[28]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block029 : decodePrefix
    (bundle.words[29]'(by decide +kernel)).toList
    (bundle.code[29]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block030 : decodePrefix
    (bundle.words[30]'(by decide +kernel)).toList
    (bundle.code[30]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block031 : decodePrefix
    (bundle.words[31]'(by decide +kernel)).toList
    (bundle.code[31]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block032 : decodePrefix
    (bundle.words[32]'(by decide +kernel)).toList
    (bundle.code[32]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block033 : decodePrefix
    (bundle.words[33]'(by decide +kernel)).toList
    (bundle.code[33]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block034 : decodePrefix
    (bundle.words[34]'(by decide +kernel)).toList
    (bundle.code[34]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block035 : decodePrefix
    (bundle.words[35]'(by decide +kernel)).toList
    (bundle.code[35]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block036 : decodePrefix
    (bundle.words[36]'(by decide +kernel)).toList
    (bundle.code[36]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block037 : decodePrefix
    (bundle.words[37]'(by decide +kernel)).toList
    (bundle.code[37]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block038 : decodePrefix
    (bundle.words[38]'(by decide +kernel)).toList
    (bundle.code[38]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block039 : decodePrefix
    (bundle.words[39]'(by decide +kernel)).toList
    (bundle.code[39]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block040 : decodePrefix
    (bundle.words[40]'(by decide +kernel)).toList
    (bundle.code[40]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block041 : decodePrefix
    (bundle.words[41]'(by decide +kernel)).toList
    (bundle.code[41]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block042 : decodePrefix
    (bundle.words[42]'(by decide +kernel)).toList
    (bundle.code[42]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block043 : decodePrefix
    (bundle.words[43]'(by decide +kernel)).toList
    (bundle.code[43]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block044 : decodePrefix
    (bundle.words[44]'(by decide +kernel)).toList
    (bundle.code[44]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block045 : decodePrefix
    (bundle.words[45]'(by decide +kernel)).toList
    (bundle.code[45]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block046 : decodePrefix
    (bundle.words[46]'(by decide +kernel)).toList
    (bundle.code[46]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block047 : decodePrefix
    (bundle.words[47]'(by decide +kernel)).toList
    (bundle.code[47]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block048 : decodePrefix
    (bundle.words[48]'(by decide +kernel)).toList
    (bundle.code[48]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block049 : decodePrefix
    (bundle.words[49]'(by decide +kernel)).toList
    (bundle.code[49]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block050 : decodePrefix
    (bundle.words[50]'(by decide +kernel)).toList
    (bundle.code[50]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block051 : decodePrefix
    (bundle.words[51]'(by decide +kernel)).toList
    (bundle.code[51]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block052 : decodePrefix
    (bundle.words[52]'(by decide +kernel)).toList
    (bundle.code[52]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block053 : decodePrefix
    (bundle.words[53]'(by decide +kernel)).toList
    (bundle.code[53]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block054 : decodePrefix
    (bundle.words[54]'(by decide +kernel)).toList
    (bundle.code[54]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block055 : decodePrefix
    (bundle.words[55]'(by decide +kernel)).toList
    (bundle.code[55]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block056 : decodePrefix
    (bundle.words[56]'(by decide +kernel)).toList
    (bundle.code[56]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block057 : decodePrefix
    (bundle.words[57]'(by decide +kernel)).toList
    (bundle.code[57]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block058 : decodePrefix
    (bundle.words[58]'(by decide +kernel)).toList
    (bundle.code[58]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block059 : decodePrefix
    (bundle.words[59]'(by decide +kernel)).toList
    (bundle.code[59]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block060 : decodePrefix
    (bundle.words[60]'(by decide +kernel)).toList
    (bundle.code[60]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block061 : decodePrefix
    (bundle.words[61]'(by decide +kernel)).toList
    (bundle.code[61]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block062 : decodePrefix
    (bundle.words[62]'(by decide +kernel)).toList
    (bundle.code[62]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block063 : decodePrefix
    (bundle.words[63]'(by decide +kernel)).toList
    (bundle.code[63]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block064 : decodePrefix
    (bundle.words[64]'(by decide +kernel)).toList
    (bundle.code[64]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block065 : decodePrefix
    (bundle.words[65]'(by decide +kernel)).toList
    (bundle.code[65]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block066 : decodePrefix
    (bundle.words[66]'(by decide +kernel)).toList
    (bundle.code[66]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block067 : decodePrefix
    (bundle.words[67]'(by decide +kernel)).toList
    (bundle.code[67]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block068 : decodePrefix
    (bundle.words[68]'(by decide +kernel)).toList
    (bundle.code[68]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
theorem block069 : decodePrefix
    (bundle.words[69]'(by decide +kernel)).toList
    (bundle.code[69]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
end STune.DecodeFacts
