#!/usr/bin/env python3
"""Read-only checks for the reviewed Ruff snapshot; never invokes Cargo or Git.

The committed checker constants and inventory are the review trust root. This
detects snapshot drift, not a malicious party able to rewrite the checker too.
"""

import argparse
import difflib
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import re
import stat
import sys
import tomllib


COMMIT = "87f0feb21a1af67195bebf94d811770393f9f447"
ARCHIVE_SHA256 = "e4613ad9fe6f7293510586649aab788e10610ab80fe9dd509ba7ac2364413631"
LOCK_SHA256 = "ccc843838d16f203d18a3410dd120e72e750a89ee42164145ae9cbf181fb6f47"
PROVENANCE_SHA256 = "5677f6a15463bca1e183d86be067af3451bc6e6e489b2ef009d3d5eee22c1a31"
PRACTICAL_CONSTRUCTION_PATCH = "patches/practical-construction-experiment.patch"
PRACTICAL_CONSTRUCTION_PATCH_SHA256 = "df1df720d122e90f9ba8ef3424aefcdb9c60f968fe5c0c62480c5a75de63393f"
PRACTICAL_CONSTRUCTION_FILES = tuple(f"crates/ruff_python_parser/src/{name}" for name in (
    "byte.rs", "lexer.rs", "parser/expression.rs", "parser/mod.rs", "parser/statement.rs", "token_source.rs"))
# Frozen dirty completed schema 22, not schema 21 at Git HEAD.
SCHEMA_22_PROVENANCE = {
    "bytes": 48891, "sha256": "3794d204bbcdbb4e5449fb5c3199e910af8decbc2575782a90eb5190a0023db7"}
SCHEMA_22_README = {
    "bytes": 39903, "sha256": "02415cee40f1d701e457cc99dba16899bfd14b26fcfb186a0dfe79046536072c"}
PRACTICAL_CONSTRUCTION_PREDECESSORS = dict(zip(PRACTICAL_CONSTRUCTION_FILES, (
    {"bytes": 49517, "sha256": "820c045b771f417dcf21a0b6cec5ebd1e15ede5542c1fba0b5f225c1c49efb09"},
    {"bytes": 107547, "sha256": "70b6bca180ffd695ad89bbe42ee66ae8ce9d1dc6cb98db14a116c2bbac0bc7b5"},
    {"bytes": 127832, "sha256": "0f5838af96a698ea9a84ca5639e78d8a3599ba6972efa0addbb9a14d67f9834f"},
    {"bytes": 62692, "sha256": "f8e35b42446fb19946f97bf167f2c0cf8bf787d4e606cb7e944e4a00e45e2194"},
    {"bytes": 162798, "sha256": "96a5d44dd086cf3bdc07523069f86bb6f73665f369905180a46d0f484aca57a5"},
    {"bytes": 52398, "sha256": "0c9ee1c78bf5dc97af264f153a122c25a38501f8f25aed112d8daef43a6f16b8"},
), strict=True))
PRACTICAL_CONSTRUCTION_OUTPUTS = dict(zip(PRACTICAL_CONSTRUCTION_FILES, (
    {"bytes": 71749, "sha256": "ad5cb32c681afeb5a50cb98ffbb9e4d71a7c740f281354aac7974f8dae8c4d4e"},
    {"bytes": 110981, "sha256": "ad176113acf94127c71d9352d3ce5433a2138b0bbac8f28aa807b8d897769a6a"},
    {"bytes": 137578, "sha256": "a48e7621ac42b33299a0b33179982bdc0702498ad8657742a36b44e0c28e8758"},
    {"bytes": 63588, "sha256": "1b352f8319cb024649dc5386270b193c1b599f6e080012e42d061f1008aad346"},
    {"bytes": 166736, "sha256": "5f3707dc65027c0b62dba5c60b6dfadedbcbd095d0c2e432ee98777c8d0f6c0b"},
    {"bytes": 57461, "sha256": "9ad93de7ece253a25f7d4764e779b2273334e10f5334bf7fddf6e60d8e5ce496"},
), strict=True))
NATIVE_PARSER_REUSE_PATCH = "patches/native-parser-reuse-experiment.patch"
NATIVE_PARSER_REUSE_PATCH_SHA256 = "beac9914649b2a8f5c062e435740424933cc65d9011e3476e997846a7e643316"
NATIVE_PARSER_REUSE_FILES = tuple(f"crates/ruff_python_parser/src/{name}" for name in (
    "byte.rs", "lexer.rs", "lexer/byte.rs", "parser/expression.rs", "parser/statement.rs", "token_source.rs"))
# Exact schema-21 bytes at actual e5986d33be3886a8e8447c84147f4ee09c1787d2.
SCHEMA_21_PROVENANCE = {
    "bytes": 47026, "sha256": "713408121904bafe752f107dd8d1636e6cfeb46bb1eb4a291f65ef784242333e"}
SCHEMA_21_README = {
    "bytes": 37740, "sha256": "8124862b35b0ccb72feaf9488c68cf4ed013e58344a9ada29259e370dec9a444"}
NATIVE_PARSER_REUSE_PREDECESSORS = dict(zip(NATIVE_PARSER_REUSE_FILES, (
    {"bytes": 42198, "sha256": "c02457eb3d107bd2782ba144a5d2e97a402be7bff765a5e2652161ecd129d30e"},
    {"bytes": 103976, "sha256": "3a0a734bea0aef449d6694135d70c4fd63bf4c750080c67fc433bdc7291da997"},
    {"bytes": 27986, "sha256": "7f9de1888234952a0c1e5e00917448f6a5305944f758fe71b1a77fb2cc35baab"},
    {"bytes": 127243, "sha256": "4b5aeddde2247b575fc3af96110adfbdcfeb109922919b10b186ea19ee8f4509"},
    {"bytes": 161120, "sha256": "bf53443b3cf1c115fa4d7ccbc5bc85da4acc9ec6389ce71a41c4a79783c8b185"},
    {"bytes": 43894, "sha256": "d0a202ea904d60ae62648e156f6228773f40393c102b9bfdd266ebc8eac82e6c"},
), strict=True))
NATIVE_PARSER_REUSE_OUTPUTS = dict(zip(NATIVE_PARSER_REUSE_FILES, (
    {"bytes": 49517, "sha256": "820c045b771f417dcf21a0b6cec5ebd1e15ede5542c1fba0b5f225c1c49efb09"},
    {"bytes": 107547, "sha256": "70b6bca180ffd695ad89bbe42ee66ae8ce9d1dc6cb98db14a116c2bbac0bc7b5"},
    {"bytes": 31901, "sha256": "f3aa0f169897fab3be7edb8b4787702f25531c73530bf4060307f1b37c28fbf2"},
    {"bytes": 127832, "sha256": "0f5838af96a698ea9a84ca5639e78d8a3599ba6972efa0addbb9a14d67f9834f"},
    {"bytes": 162798, "sha256": "96a5d44dd086cf3bdc07523069f86bb6f73665f369905180a46d0f484aca57a5"},
    {"bytes": 52398, "sha256": "0c9ee1c78bf5dc97af264f153a122c25a38501f8f25aed112d8daef43a6f16b8"},
), strict=True))
NESTED_STAR_EXPRESSION_PATCH = "patches/nested-star-expression-compatibility-experiment.patch"
NESTED_STAR_EXPRESSION_PATCH_SHA256 = "9e016ec9734ae8576c5f8be0ed3522fd64b98e4ae688b39de88ed95043d84d2a"
NESTED_STAR_EXPRESSION_SOURCE = "crates/ruff_python_parser/src/parser/expression.rs"
# Frozen schema-20 input, derived by reversing only the four added lines, never HEAD.
NESTED_STAR_EXPRESSION_PREDECESSOR = {
    "bytes": 127069,
    "sha256": "7325aeedfacd8b0db61978c799b6981bf219c93a8e83c71e82d9f8714ae4ec65",
}
NESTED_STAR_EXPRESSION_OUTPUT_SHA256 = "4b5aeddde2247b575fc3af96110adfbdcfeb109922919b10b186ea19ee8f4509"
GROUPING_PRECEDENCE_PATCH = "patches/grouping-precedence-compatibility-experiment.patch"
GROUPING_PRECEDENCE_PATCH_SHA256 = "7f6e53eb904dd25b1ffb9c4b6c9686baca063cc153009f8dedb05f0a4e0bd6be"
GROUPING_PRECEDENCE_SOURCE = "crates/ruff_python_parser/src/parser/expression.rs"
# Frozen schema-19 expression, derived by removing only the five-line addition.
GROUPING_PRECEDENCE_PREDECESSOR = {
    "bytes": 126787,
    "sha256": "73728817362c99e0632c56500a8da6928a1607dea8df16e6e06ecd3ee7de4f8a",
}
GROUPING_PRECEDENCE_OUTPUT_SHA256 = "7325aeedfacd8b0db61978c799b6981bf219c93a8e83c71e82d9f8714ae4ec65"
STATEMENT_PRODUCTION_PATCH = "patches/statement-production-compatibility-experiment.patch"
STATEMENT_PRODUCTION_PATCH_SHA256 = "89640cf79a13793e5873b88ca67c51ec747947eaa8e3ff41c6e361e8e9bc7189"
STATEMENT_PRODUCTION_SOURCE = "crates/ruff_python_parser/src/parser/statement.rs"
# Frozen schema-18 inventory input, including dirty Barry-16, never HEAD.
STATEMENT_PRODUCTION_PREDECESSOR = {
    "bytes": 160478,
    "sha256": "10a8c8659684336867a49309ad7f7e1a8d72023e526b480f3b652595e72007df",
}
STATEMENT_PRODUCTION_OUTPUT_SHA256 = "bf53443b3cf1c115fa4d7ccbc5bc85da4acc9ec6389ce71a41c4a79783c8b185"
PATTERN_PRODUCTION_PATCH = "patches/pattern-production-compatibility-experiment.patch"
PATTERN_PRODUCTION_PATCH_SHA256 = "84350aefc7b448eda4413ec597e3548bfc79d66ee8dae3eeff088b4e7fe9c10b"
PATTERN_PRODUCTION_SOURCE = "crates/ruff_python_parser/src/parser/pattern.rs"
# Frozen schema-17 inventory input, not a moving HEAD or current-sidecar anchor.
PATTERN_PRODUCTION_PREDECESSOR = {
    "bytes": 34406,
    "sha256": "58e711ad13f3aae18e8b136c0be7cce9148545183cb05f6791b101ca24261dee",
}
PATTERN_PRODUCTION_OUTPUT_SHA256 = "7bc70bec8d2710ce847c035d45f459113e282188855a55d090b5ee7b52d675a5"
ARGUMENT_PATCH_SHA256 = "86adf7b07725e475632949159eeb895eceb7d89d9bc9c1ca5503b624d1c1fc3f"
ARGUMENT_SOURCE_SHA256 = "34162bcf2c6f5179a38a787c9ce1bd49751dac7b243ababe24644ce01bee7df4"
PARAMETER_PATCH_SHA256 = "5a98d1ccd3823c48037d4770200ba4c7145446a58fde4863ea83a0468f18ec98"
PARAMETER_SOURCE_SHA256 = "622cb9de46cb660132353cf8be1df708b530bbeae25f2ce23b8347dbc1898de9"
DECORATOR_PATCH_SHA256 = "aa8c9eb259e162eb512f834a1cf18574159ed4d902f1e82fb0f872d2a622ac3d"
DECORATOR_SOURCE_SHA256 = "01666ab6f4024e6c44e55a1e60ef190dbad6fd96bd316886b347eabc41e6e8f4"
SEQUENCE_PATCH_SHA256 = "60fc9f780c1da6068b750a6b7e5ead373b216a43577cea33d10c62e92f6dbdab"
SEQUENCE_SOURCE_SHA256 = "ef59505d2a811fc26e988f8e70dcf85f1d3e11c493ea8d84c455e8262000d8e6"
SUITE_PATCH_SHA256 = "198d1f67090568b72f1b02c80a5360dab58be9b2e97591a5893af9e77c77b498"
SUITE_SOURCE_SHA256 = "0f066578c1c3b7232c3125f77a99f2e7fc8e9cb034fed851c9dc936d265b5e27"
MATCH_CASE_PATCH_SHA256 = "a1a533f80cc28221191ed44636a34c903dd1b6d37e3408fbe8984ecbdd540d8a"
MATCH_CASE_SOURCE_SHA256 = "b641451b065a0c56bfaa939304317ea9353790261059c65c7ea7c97f8e2a3e79"
DICTIONARY_ITEM_PATCH_SHA256 = "d4a38ca88fcb986c8778a43fb90a588f4c88b0d2412ec7614fffa61710fdaa31"
DICTIONARY_ITEM_SOURCE_SHA256 = "c0940cbc5fa30b13c642a9c6a5f9a36d81bceed01ebb83470b44915ddbde70a5"
FUNCTION_FIELD_PATCH_SHA256 = "11e3c8ca87c4848c7b2eeab5c379de063ce75fbd03bac53f29eb354e66a9c3ca"
FUNCTION_FIELD_SOURCE_SHA256 = "7fb4ee4c53dcf786ff2df682a9623d765681e19d9888759b5260185253e3acfd"
PLAIN_NAME_FIRST_CALL_PATCH_SHA256 = "db1f5291a0b5dd44235c70ca79be916c2274d14d976a7c0fc86e3b8b618b6e4c"
PLAIN_NAME_FIRST_CALL_SOURCE_SHA256 = "20a2b6164669604e320df93fecadfa273eeb1b30325566fd20cf55c6095d29b2"
CLASS_FIELD_PATCH_SHA256 = "282e2e864cfc13a17f5e9f0998044867fee2ae6cdaa20e516b6c103fb1ef3b03"
CLASS_FIELD_SOURCE_SHA256 = "6b71abc84dd335881d29344c2b37f7bf5c6e8633d295058c58fc962185dbb375"
RESOURCE_PATCH = "patches/resource-origin-experiment.patch"
INDENTATION_PATCH = "patches/indentation-compatibility-experiment.patch"
INDENTATION_PATCH_SHA256 = "b083d3716523586756e8fe4282aef26da351671ff23117174b7f12b26cf929ad"
INDENTATION_SOURCE = "crates/ruff_python_parser/src/lexer/indentation.rs"
BARRY_PATCH = "patches/barry-compatibility-experiment.patch"
BARRY_PATCH_SHA256 = "3dc23cab722275166f0e6642acfebbfda5eeb676b7962c3587850174e7048791"
BARRY_FILES = tuple(f"crates/ruff_python_parser/src/parser/{name}.rs"
                     for name in ("mod", "expression", "statement", "options"))
NAMED_EXPRESSION_TARGET_PATCH = "patches/named-expression-target-compatibility-experiment.patch"
NAMED_EXPRESSION_TARGET_PATCH_SHA256 = "f0fcbe205c81603f36d81f89bcc9c9c56f6de0e26129a90bd1f48d14141663a2"
NAMED_EXPRESSION_TARGET_FILES = tuple(f"crates/ruff_python_parser/src/parser/{name}.rs"
                                     for name in ("expression", "options"))
# Frozen schema-16 inventory records, including the dirty Barry-16 checkpoint.
NAMED_EXPRESSION_TARGET_PREDECESSORS = dict(zip(NAMED_EXPRESSION_TARGET_FILES, (
    {"bytes": 126448, "sha256": "c5b76e7f7b8164c0eec3e89a674f5c5b169781db1b6fd018495d81fb3388baee"},
    {"bytes": 2049, "sha256": "1707a43050c286a7140e6a021f9100953f59fa25e9e9fb5101e42f9be25d0d32"},
), strict=True))
NAMED_EXPRESSION_TARGET_OUTPUT_SHA256 = dict(zip(NAMED_EXPRESSION_TARGET_FILES, (
    "73728817362c99e0632c56500a8da6928a1607dea8df16e6e06ecd3ee7de4f8a",
    "34ac570ee91403c7bd130a5989fb59189c177f7a93f37af05e3fedff416f6ee7",
), strict=True))
# Frozen schema-15 inventory records, including the dirty layer-15 checkpoint.
BARRY_PREDECESSORS = dict(zip(BARRY_FILES, (
    {"bytes": 62395, "sha256": "c6c3701c5d6d10c9dbeedd1f65fb13ce0671b3d3cbaa25b15535cbc3511af589"},
    {"bytes": 125382, "sha256": "58d45cc96b3e9dc4a62b94db94dff08626a3cc061a60cd55bb73457e1cc6ef3a"},
    {"bytes": 159865, "sha256": "60b9d5a6fd4b90245ba5bfb8fd2d27e5b956feab23192fbfe6af570e7f7d89a9"},
    {"bytes": 2025, "sha256": "9aae4bfecf678023dc9bb49159d96318ec956f208d4e72e9b54e4a8e728ae1cf"},
), strict=True))
BARRY_OUTPUT_SHA256 = dict(zip(BARRY_FILES, (
    "f8e35b42446fb19946f97bf167f2c0cf8bf787d4e606cb7e944e4a00e45e2194",
    "c5b76e7f7b8164c0eec3e89a674f5c5b169781db1b6fd018495d81fb3388baee",
    "10a8c8659684336867a49309ad7f7e1a8d72023e526b480f3b652595e72007df",
    "1707a43050c286a7140e6a021f9100953f59fa25e9e9fb5101e42f9be25d0d32",
), strict=True))
# Schema-14 bytes, unchanged since F1; not an inferred current-sidecar anchor.
INDENTATION_PREDECESSOR = {
    "bytes": 5229,
    "sha256": "9af13361dbd78142f499b5fce50218277e2ecb58209c336f1ba8404a971dbb86",
}
RESOURCE_PATCH_SHA256 = "cabc9a605c058c790e90941e416c0de7183b95ff78a31b3e1a26a3b74df9c5fc"
RESOURCE_BYTE_SOURCE_SHA256 = "7f9de1888234952a0c1e5e00917448f6a5305944f758fe71b1a77fb2cc35baab"
RESOURCE_PARSER_SOURCE_SHA256 = "c02457eb3d107bd2782ba144a5d2e97a402be7bff765a5e2652161ecd129d30e"
RESOURCE_FILES = (
    "crates/ruff_python_parser/src/byte.rs",
    "crates/ruff_python_parser/src/lexer.rs",
    "crates/ruff_python_parser/src/lexer/byte.rs",
    "crates/ruff_python_parser/src/lexer/cursor.rs",
    "crates/ruff_python_parser/src/parser/mod.rs",
    "crates/ruff_python_parser/src/token_source.rs",
)
# Exact committed schema-13 inputs at 72ba04fdb30f1bc451c332dd171811f9890fc193.
# None of the thirteen older layers or WORKTREE predecessor receipts is rebased.
RESOURCE_PREDECESSORS = dict(zip(RESOURCE_FILES, (
    {"bytes": 34639, "sha256": CLASS_FIELD_SOURCE_SHA256},
    {"bytes": 102650, "sha256": "b2a695c560189a04302b909d5a44b4634ac1aaa94a145de395d5b2e4a0963479"},
    {"bytes": 20182, "sha256": "51e1a17a6f917b099e2f418286a1e9dea1a44630ccb0e2adc9c8a96223c6e40f"},
    {"bytes": 6402, "sha256": "944e7dda4765d66159fb926e3b2e60d276dc1b1749ccfbff0e478f1195bf03f7"},
    {"bytes": 62034, "sha256": "b25859a73c4a4d00e7f80e309d52231fd8217db2664b4093cd955a1fa8fff035"},
    {"bytes": 42575, "sha256": "59c896e30ea9525b7b32da1de61c5ba8ec34c345ea539f5ce41e70ab252fb775"},
), strict=True))
PRISTINE_SHA256 = "7e25402b858763700567914d71410161c80128b29605de3cdb29c8f03eafe44b"
POLICY_PATCH_SHA256 = "e79a66530f58f63371c0423f5f0469ff82f9b0193f57b6ba8672c3c33aa4e90e"
BYTE_PATCH_SHA256 = "4f4d3a244236a3e730ab805716f23f581483fa6e7a38060b1ea10c344fe5aac5"
F1_BYTE_SOURCE_SHA256 = "d8e617b7bb9401e96263997b99151cfa02e3dd0af1254a384c7569e12d2fec94"
BYTE_SOURCE_SHA256 = "51e1a17a6f917b099e2f418286a1e9dea1a44630ccb0e2adc9c8a96223c6e40f"
BYTE_PARSER_PATCH_SHA256 = "c4a65d811a5d8bd8d2aca121c75219e6a5f2c00a4b04957278dc02157d9daf45"
BYTE_PARSER_SOURCE_SHA256 = "3ff0ea87b77a23f7a594477007d6c8e180456dca0467dafb7012165b6f635e86"
BYTE_SOURCE = "crates/ruff_python_parser/src/lexer/byte.rs"
BYTE_PARSER_SOURCE = "crates/ruff_python_parser/src/byte.rs"
ARGUMENT_PATCH = "patches/argument-construction-experiment.patch"
ARGUMENT_FILES = (
    BYTE_PARSER_SOURCE,
    "crates/ruff_python_parser/src/token_source.rs",
    "crates/ruff_python_parser/src/parser/expression.rs",
)
# Exact cefd157/F2 predecessors, including the separately authored parser bridge.
F2_PREDECESSORS = dict(zip(ARGUMENT_FILES, (
    {"bytes": 15510, "sha256": BYTE_PARSER_SOURCE_SHA256},
    {"bytes": 19172, "sha256": "10299d30e835a0ce411bba04f46855a485a65bb16f3ac763312d00d5f6113408"},
    {"bytes": 119294, "sha256": "4448214cf4761208e892005f0c8c542ab00af7e810f498de5c461316387143cc"},
), strict=True))
PARAMETER_PATCH = "patches/parameter-construction-experiment.patch"
PARAMETER_FILES = (
    BYTE_PARSER_SOURCE,
    "crates/ruff_python_parser/src/token_source.rs",
    "crates/ruff_python_parser/src/parser/statement.rs",
)
# Exact 39275cf/F3c1 outputs; statement.rs is unchanged since F2.
F3C1_PREDECESSORS = dict(zip(PARAMETER_FILES, (
    {"bytes": 19011, "sha256": ARGUMENT_SOURCE_SHA256},
    {"bytes": 20895, "sha256": "b8e6a1445656934916887f2917456d798a137d753df63e9b921e647d19207837"},
    {"bytes": 149993, "sha256": "5c4d7af4d53ae9e8fa9eb37449e9891d648d65f0838e641f21c2aab8f9be63ca"},
), strict=True))
DECORATOR_PATCH = "patches/decorator-construction-experiment.patch"
DECORATOR_FILES = (
    BYTE_PARSER_SOURCE,
    "crates/ruff_python_parser/src/token_source.rs",
    "crates/ruff_python_parser/src/parser/statement.rs",
)
# Exact 25964d5/F3c2 outputs, including the separately authored parser bridge.
F3C2_PREDECESSORS = dict(zip(DECORATOR_FILES, (
    {"bytes": 20233, "sha256": PARAMETER_SOURCE_SHA256},
    {"bytes": 22627, "sha256": "b26e639339d40afc615fa2a98a68cccfe4df2af2a5563208e1bd83a41f41feee"},
    {"bytes": 151817, "sha256": "a702475a346a39fd5c48a4ad6c150d379585b2ae1d612ce31184afc32c37aad5"},
), strict=True))
SEQUENCE_PATCH = "patches/sequence-construction-experiment.patch"
SEQUENCE_FILES = (
    BYTE_PARSER_SOURCE,
    "crates/ruff_python_parser/src/token_source.rs",
    "crates/ruff_python_parser/src/parser/expression.rs",
)
# Exact 85e9b40/F3c3 outputs; expression.rs is unchanged since F3c1.
F3C3_PREDECESSORS = dict(zip(SEQUENCE_FILES, (
    {"bytes": 21094, "sha256": DECORATOR_SOURCE_SHA256},
    {"bytes": 24359, "sha256": "bfec4569956a3a0084ae7afedc845fc329fd2b201850a6ab9dcf04fcfc8906f6"},
    {"bytes": 120617, "sha256": "864603edbe1da9dab2271548e9ce744142e31243deb252a17c8adeb42f73e06d"},
), strict=True))
SUITE_PATCH = "patches/suite-construction-experiment.patch"
SUITE_FILES = (
    BYTE_PARSER_SOURCE,
    "crates/ruff_python_parser/src/token_source.rs",
    "crates/ruff_python_parser/src/parser/statement.rs",
)
# Frozen F3c4 working-tree outputs, not HEAD (85e9b40/F3c3).
# Reconstruct via the pinned seventh patch; statement.rs is unchanged since F3c3.
F3C4_PREDECESSORS = dict(zip(SUITE_FILES, (
    {"bytes": 22258, "sha256": SEQUENCE_SOURCE_SHA256},
    {"bytes": 26098, "sha256": "3b269c5906fb744caea5bd12d319ddc15c7188cc969b705cd16beb1b6e350f24"},
    {"bytes": 153018, "sha256": "489f920f67c22384e37a4f7b2a5a46dcf5c05ae31d33475dd17c76204af63fc8"},
), strict=True))
MATCH_CASE_PATCH = "patches/match-case-construction-experiment.patch"
MATCH_CASE_FILES = (
    BYTE_PARSER_SOURCE,
    "crates/ruff_python_parser/src/token_source.rs",
    "crates/ruff_python_parser/src/parser/statement.rs",
)
# Exact 7f1fc11/F3c5 outputs; the eighth layer's older working-tree inputs stay frozen.
F3C5_PREDECESSORS = dict(zip(MATCH_CASE_FILES, (
    {"bytes": 23894, "sha256": SUITE_SOURCE_SHA256},
    {"bytes": 29618, "sha256": "57f2d1e6329ba09c670b86fd5c58a3ab5f89c61437fdd04811e8b2cecfa7c724"},
    {"bytes": 155342, "sha256": "ab3cabb262f641feb36b9038d616998714ecacf3d746f23b46d440e76c4ef83f"},
), strict=True))
DICTIONARY_ITEM_PATCH = "patches/dictionary-item-construction-experiment.patch"
DICTIONARY_ITEM_FILES = (
    BYTE_PARSER_SOURCE,
    "crates/ruff_python_parser/src/token_source.rs",
    "crates/ruff_python_parser/src/parser/expression.rs",
)
# Exact bd6d0a4/F3c6 outputs; expression.rs is unchanged since F3c4.
F3C6_PREDECESSORS = dict(zip(DICTIONARY_ITEM_FILES, (
    {"bytes": 24726, "sha256": MATCH_CASE_SOURCE_SHA256},
    {"bytes": 31355, "sha256": "022d758e1109106d57bf0a50bb07399ece089e7f089394d80fbe9997521e435b"},
    {"bytes": 122850, "sha256": "ee0dd36f33b1b31f1c2e88e661d30f08bd171b2cbe130ab0e657a350746f4511"},
), strict=True))
FUNCTION_FIELD_PATCH = "patches/function-field-construction-experiment.patch"
FUNCTION_FIELD_FILES = (
    BYTE_PARSER_SOURCE,
    "crates/ruff_python_parser/src/token_source.rs",
    "crates/ruff_python_parser/src/parser/statement.rs",
)
# Frozen F3c7 working-tree outputs, not HEAD (bd6d0a4/F3c6).
# Reconstruct via the pinned tenth patch; statement.rs is unchanged since F3c6.
F3C7_PREDECESSORS = dict(zip(FUNCTION_FIELD_FILES, (
    {"bytes": 25600, "sha256": DICTIONARY_ITEM_SOURCE_SHA256},
    {"bytes": 33137, "sha256": "9cd3bbadf3076cf9c8c5a01b73304f5e71b5448fa23c8655051af653d2c5c842"},
    {"bytes": 156447, "sha256": "7c1cd70863f9558aa20ad41275328d6525c0e3e363215d521ec71b4ffafe84e7"},
), strict=True))
PLAIN_NAME_FIRST_CALL_PATCH = "patches/plain-name-first-call-construction-experiment.patch"
PLAIN_NAME_FIRST_CALL_FILES = (
    BYTE_PARSER_SOURCE,
    "crates/ruff_python_parser/src/token_source.rs",
    "crates/ruff_python_parser/src/parser/expression.rs",
)
# Exact be61383/F3c8 outputs; expression.rs is unchanged since F3c7.
F3C8_PREDECESSORS = dict(zip(PLAIN_NAME_FIRST_CALL_FILES, (
    {"bytes": 29670, "sha256": FUNCTION_FIELD_SOURCE_SHA256},
    {"bytes": 37578, "sha256": "e128f507dd89baa1883421dd97fc6cab38e7b2c0ae530c62724a7bcaaefa3679"},
    {"bytes": 123599, "sha256": "e9518672e4837921a3ec928afb8fddafa5d60ed8aa04ddd33e8033615deb4494"},
), strict=True))
CLASS_FIELD_PATCH = "patches/class-field-construction-experiment.patch"
CLASS_FIELD_FILES = (
    BYTE_PARSER_SOURCE,
    "crates/ruff_python_parser/src/token_source.rs",
    "crates/ruff_python_parser/src/parser/statement.rs",
)
# Frozen F3c9 working-tree outputs, not HEAD (be61383/F3c8).
# Reconstruct via the pinned twelfth patch; statement.rs is unchanged since F3c8.
F3C9_PREDECESSORS = dict(zip(CLASS_FIELD_FILES, (
    {"bytes": 32120, "sha256": PLAIN_NAME_FIRST_CALL_SOURCE_SHA256},
    {"bytes": 39829, "sha256": "82a774c292a0df8bd1c3b798fc16b09f19c0f8d2472e063ae666e772b195f77d"},
    {"bytes": 159005, "sha256": "59fac68416433f7d87e8bfaf05d5642b44529668a2375d6b2e102d2f51a1eee5"},
), strict=True))
MAX_FILE_BYTES = 2 * 1024 * 1024
MAX_TOTAL_BYTES = 4 * 1024 * 1024
SHA256 = re.compile(r"[0-9a-f]{64}\Z")
POLICY_FILES = (
    "crates/ruff_python_parser/src/parser/options.rs",
    "crates/ruff_python_parser/src/parser/expression.rs",
    "crates/ruff_python_parser/src/parser/statement.rs",
    "crates/ruff_python_parser/src/parser/pattern.rs",
)
BYTE_LEXER_FILES = (
    "crates/ruff_python_parser/src/lexer.rs",
    "crates/ruff_python_parser/src/lexer/cursor.rs",
    "crates/ruff_python_parser/src/lexer/indentation.rs",
    "crates/ruff_python_parser/src/lexer/interpolated_string.rs",
)
BYTE_PARSER_FILES = (
    "crates/ruff_python_ast/src/nodes.rs",
    "crates/ruff_python_ast/src/comparable.rs",
    "crates/ruff_python_parser/src/lib.rs",
    "crates/ruff_python_parser/src/token_source.rs",
    "crates/ruff_python_parser/src/parser/mod.rs",
    "crates/ruff_python_parser/src/parser/expression.rs",
    "crates/ruff_python_parser/src/parser/statement.rs",
    "crates/ruff_python_parser/src/parser/pattern.rs",
    "crates/ruff_python_parser/src/parser/progress.rs",
)
# These are post-policy inputs to F2, not hashes of the current source files.
POLICY_OUTPUT_SHA256 = dict(zip(POLICY_FILES, (
    "9aae4bfecf678023dc9bb49159d96318ec956f208d4e72e9b54e4a8e728ae1cf",
    "c79561ea157ae483f50a809d9ae667871640125de0865a95d59861fa4dee5ded",
    "fc32574c5850b85b444ec408b992b209f37c73bd86385f88425638e04d20e1c9",
    "4b12b54bad12cccd9f58b5ed99ef7f5845dd868b9358b60c7d1368694851b1f8",
), strict=True))
LOCAL = {
    "ruff_python_parser": ("ruff_python_ast", "ruff_python_trivia", "ruff_text_size"),
    "ruff_python_ast": ("ruff_python_trivia", "ruff_source_file", "ruff_text_size"),
    "ruff_python_trivia": ("ruff_text_size", "ruff_source_file"),
    "ruff_source_file": ("ruff_text_size",),
    "ruff_text_size": (),
}
REGISTRY = {
    "ruff_python_parser": {
        "bitflags": "2.5.0", "bstr": "=1.12.0", "compact_str": "=0.9.0",
        "memchr": "2.7.1", "rustc-hash": "=2.1.1", "static_assertions": "=1.1.0",
        "unicode-ident": "1.0.12", "unicode_names2": "=1.3.0",
        "unicode-normalization": "=0.1.24",
    },
    "ruff_python_ast": {
        "aho-corasick": "1.1.3", "bitflags": "2.5.0", "compact_str": "=0.9.0",
        "is-macro": "=0.3.7", "itertools": "=0.14.0", "memchr": "2.7.1",
        "rustc-hash": "=2.1.1", "thiserror": "2.0.0",
    },
    "ruff_python_trivia": {"itertools": "=0.14.0", "unicode-ident": "1.0.12"},
    "ruff_source_file": {"memchr": "2.7.1"},
    "ruff_text_size": {},
}
EXCLUDED_FEATURES = {
    "ruff_python_ast": ('cfg(feature, values("cache", "salsa", "schemars", "serde"))',),
    "ruff_source_file": ('cfg(feature, values("serde"))',),
    "ruff_text_size": ('cfg(feature, values("schemars", "serde"))',),
}


class VendorError(ValueError):
    """The reviewed snapshot boundary was violated."""


def require(condition, message):
    if not condition:
        raise VendorError(message)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, f"duplicate JSON key: {key}")
        result[key] = value
    return result


def safe_path(name):
    require(isinstance(name, str), "inventory path must be a string")
    p = PurePosixPath(name)
    require(
        bool(name) and not p.is_absolute() and p.as_posix() == name
        and all(part not in (".", "..") for part in p.parts)
        and "\\" not in name and ":" not in name
        and not any(ord(c) < 32 or ord(c) == 127 for c in name),
        f"unsafe inventory path: {name!r}",
    )
    return p


def validate_records(records):
    require(isinstance(records, dict) and 0 < len(records) <= 108, "invalid inventory size")
    total = 0
    for name, item in records.items():
        safe_path(name)
        require(isinstance(item, dict) and set(item) == {"bytes", "sha256"}, f"invalid record: {name}")
        require(type(item["bytes"]) is int and 0 <= item["bytes"] <= MAX_FILE_BYTES, f"invalid size: {name}")
        require(isinstance(item["sha256"], str) and SHA256.fullmatch(item["sha256"]), f"invalid hash: {name}")
        total += item["bytes"]
    require(total <= MAX_TOTAL_BYTES, "inventory exceeds byte bound")


def parse_provenance(data):
    require(len(data) <= 128 * 1024, "provenance exceeds byte bound")
    value = json.loads(data, object_pairs_hook=unique_object)
    require(isinstance(value, dict) and set(value) == {
        "schema_version", "upstream", "pristine_sources", "policy", "files",
        "byte_lexer_experiment", "byte_parser_experiment", "local_sources",
        "argument_construction_experiment", "parameter_construction_experiment",
        "decorator_construction_experiment", "sequence_construction_experiment",
        "suite_construction_experiment", "match_case_construction_experiment",
        "dictionary_item_construction_experiment",
        "function_field_construction_experiment",
        "plain_name_first_call_construction_experiment",
        "class_field_construction_experiment",
        "resource_origin_experiment",
        "indentation_compatibility_experiment",
        "barry_compatibility_experiment",
        "named_expression_target_compatibility_experiment",
        "pattern_production_compatibility_experiment",
        "statement_production_compatibility_experiment",
        "grouping_precedence_compatibility_experiment",
        "nested_star_expression_compatibility_experiment",
        "native_parser_reuse_experiment",
        "practical_construction_experiment",
    }, "unknown or missing provenance fields")
    require(type(value["schema_version"]) is int and value["schema_version"] == 23, "unknown schema version")
    require(value["upstream"] == {
        "repository": "https://github.com/astral-sh/ruff", "tag": "0.12.0",
        "commit": COMMIT,
        "archive_url": f"https://codeload.github.com/astral-sh/ruff/tar.gz/{COMMIT}",
        "archive_sha256": ARCHIVE_SHA256, "lock_sha256": LOCK_SHA256,
    }, "upstream pin/retrieval metadata changed")
    validate_records(value["pristine_sources"])
    validate_records(value["files"])
    pristine = value["pristine_sources"]
    require(len(pristine) == 65 and all(
        len(PurePosixPath(p).parts) >= 4 and PurePosixPath(p).parts[0] == "crates"
        and PurePosixPath(p).parts[1] in LOCAL and PurePosixPath(p).parts[2] == "src"
        and p.endswith(".rs") for p in pristine
    ), "unexpected pristine source membership")
    canonical = json.dumps(pristine, sort_keys=True, separators=(",", ":")).encode()
    require(digest(canonical) == PRISTINE_SHA256, "pristine source reference changed")
    # Restore all six layer-23 overlaps before comparing ANY historical map.
    schema22_files = {**value["files"], **{
        name: record for name, record in PRACTICAL_CONSTRUCTION_PREDECESSORS.items()
        if name in value["files"]}}
    # Older maps must compare against frozen schema-21 outputs, not layer 22/23.
    current_files = {**schema22_files, **{
        name: record for name, record in NATIVE_PARSER_REUSE_PREDECESSORS.items()
        if name in value["files"]}}
    # Historical mappings describe historical outputs, never the moving inventory.
    files = {**current_files, **BARRY_PREDECESSORS, **RESOURCE_PREDECESSORS,
             PATTERN_PRODUCTION_SOURCE: PATTERN_PRODUCTION_PREDECESSOR,
             INDENTATION_SOURCE: INDENTATION_PREDECESSOR}
    require("provenance.json" not in files, "provenance must not inventory itself")
    for group, names in (("policy", POLICY_FILES), ("byte_lexer_experiment", BYTE_LEXER_FILES),
                         ("byte_parser_experiment", BYTE_PARSER_FILES),
                         ("argument_construction_experiment", ARGUMENT_FILES),
                         ("parameter_construction_experiment", PARAMETER_FILES),
                         ("decorator_construction_experiment", DECORATOR_FILES),
                         ("sequence_construction_experiment", SEQUENCE_FILES),
                         ("suite_construction_experiment", SUITE_FILES),
                         ("match_case_construction_experiment", MATCH_CASE_FILES),
                         ("dictionary_item_construction_experiment", DICTIONARY_ITEM_FILES),
                         ("function_field_construction_experiment", FUNCTION_FIELD_FILES),
                         ("plain_name_first_call_construction_experiment", PLAIN_NAME_FIRST_CALL_FILES),
                         ("class_field_construction_experiment", CLASS_FIELD_FILES)):
        require(isinstance(value[group], dict) and set(value[group]) == set(names), f"unexpected {group} files")
        if group not in ("argument_construction_experiment", "parameter_construction_experiment",
                         "decorator_construction_experiment", "sequence_construction_experiment",
                          "suite_construction_experiment", "match_case_construction_experiment",
                            "dictionary_item_construction_experiment", "function_field_construction_experiment",
                             "plain_name_first_call_construction_experiment", "class_field_construction_experiment"):
            require(set(names) <= set(pristine), f"non-upstream {group} files")
        for name in names:
            require(name in current_files, f"missing {group} inventory: {name}")
            if group == "parameter_construction_experiment":
                require(value[group][name] == {
                    "original_bytes": F3C1_PREDECESSORS[name]["bytes"],
                    "original_sha256": F3C1_PREDECESSORS[name]["sha256"],
                    "patched_sha256": F3C2_PREDECESSORS[name]["sha256"],
                }, f"{group} hash mapping changed: {name}")
                require(type(value[group][name]["original_bytes"]) is int,
                        f"{group} predecessor size changed: {name}")
                continue
            if group == "decorator_construction_experiment":
                require(value[group][name] == {
                    "original_bytes": F3C2_PREDECESSORS[name]["bytes"],
                    "original_sha256": F3C2_PREDECESSORS[name]["sha256"],
                    "patched_sha256": (F3C3_PREDECESSORS[name]["sha256"] if name in F3C3_PREDECESSORS
                                       else F3C4_PREDECESSORS[name]["sha256"]),
                }, f"{group} hash mapping changed: {name}")
                require(type(value[group][name]["original_bytes"]) is int,
                        f"{group} predecessor size changed: {name}")
                continue
            if group == "sequence_construction_experiment":
                require(value[group][name] == {
                    "original_bytes": F3C3_PREDECESSORS[name]["bytes"],
                    "original_sha256": F3C3_PREDECESSORS[name]["sha256"],
                    "patched_sha256": (F3C4_PREDECESSORS[name]["sha256"] if name in F3C4_PREDECESSORS
                                       else F3C6_PREDECESSORS[name]["sha256"]),
                }, f"{group} hash mapping changed: {name}")
                require(type(value[group][name]["original_bytes"]) is int,
                        f"{group} predecessor size changed: {name}")
                continue
            if group == "suite_construction_experiment":
                require(value[group][name] == {
                    "original_bytes": F3C4_PREDECESSORS[name]["bytes"],
                    "original_sha256": F3C4_PREDECESSORS[name]["sha256"],
                    "patched_sha256": F3C5_PREDECESSORS[name]["sha256"],
                }, f"{group} hash mapping changed: {name}")
                require(type(value[group][name]["original_bytes"]) is int,
                        f"{group} predecessor size changed: {name}")
                continue
            if group == "match_case_construction_experiment":
                require(value[group][name] == {
                    "original_bytes": F3C5_PREDECESSORS[name]["bytes"],
                    "original_sha256": F3C5_PREDECESSORS[name]["sha256"],
                    "patched_sha256": (F3C6_PREDECESSORS[name]["sha256"] if name in F3C6_PREDECESSORS
                                       else F3C7_PREDECESSORS[name]["sha256"]),
                }, f"{group} hash mapping changed: {name}")
                require(type(value[group][name]["original_bytes"]) is int,
                        f"{group} predecessor size changed: {name}")
                continue
            if group == "dictionary_item_construction_experiment":
                require(value[group][name] == {
                    "original_bytes": F3C6_PREDECESSORS[name]["bytes"],
                    "original_sha256": F3C6_PREDECESSORS[name]["sha256"],
                    "patched_sha256": (F3C7_PREDECESSORS[name]["sha256"] if name in F3C7_PREDECESSORS
                                       else F3C8_PREDECESSORS[name]["sha256"]),
                }, f"{group} hash mapping changed: {name}")
                require(type(value[group][name]["original_bytes"]) is int,
                        f"{group} predecessor size changed: {name}")
                continue
            if group == "function_field_construction_experiment":
                require(value[group][name] == {
                    "original_bytes": F3C7_PREDECESSORS[name]["bytes"],
                    "original_sha256": F3C7_PREDECESSORS[name]["sha256"],
                    "patched_sha256": (F3C8_PREDECESSORS[name]["sha256"] if name in F3C8_PREDECESSORS
                                       else F3C9_PREDECESSORS[name]["sha256"]),
                }, f"{group} hash mapping changed: {name}")
                require(type(value[group][name]["original_bytes"]) is int,
                        f"{group} predecessor size changed: {name}")
                continue
            if group == "plain_name_first_call_construction_experiment":
                require(value[group][name] == {
                    "original_bytes": F3C8_PREDECESSORS[name]["bytes"],
                    "original_sha256": F3C8_PREDECESSORS[name]["sha256"],
                    "patched_sha256": (F3C9_PREDECESSORS[name]["sha256"] if name in F3C9_PREDECESSORS
                                       else files[name]["sha256"]),
                }, f"{group} hash mapping changed: {name}")
                require(type(value[group][name]["original_bytes"]) is int,
                        f"{group} predecessor size changed: {name}")
                continue
            if group == "class_field_construction_experiment":
                require(value[group][name] == {
                    "original_bytes": F3C9_PREDECESSORS[name]["bytes"],
                    "original_sha256": F3C9_PREDECESSORS[name]["sha256"],
                    "patched_sha256": files[name]["sha256"],
                }, f"{group} hash mapping changed: {name}")
                require(type(value[group][name]["original_bytes"]) is int,
                        f"{group} predecessor size changed: {name}")
                continue
            original = (F2_PREDECESSORS[name]["sha256"] if group == "argument_construction_experiment"
                        else pristine[name]["sha256"])
            patched = files[name]["sha256"]
            if group == "policy":
                patched = POLICY_OUTPUT_SHA256[name]
                if name not in BYTE_PARSER_FILES:
                    require(patched == files[name]["sha256"], f"policy hash mapping changed: {name}")
            elif group == "byte_parser_experiment":
                if name in POLICY_OUTPUT_SHA256:
                    original = POLICY_OUTPUT_SHA256[name]
                if name in F2_PREDECESSORS:
                    patched = F2_PREDECESSORS[name]["sha256"]
                elif name in F3C1_PREDECESSORS:
                    patched = F3C1_PREDECESSORS[name]["sha256"]
            elif group == "argument_construction_experiment":
                patched = (F3C1_PREDECESSORS[name]["sha256"] if name in F3C1_PREDECESSORS
                           else F3C3_PREDECESSORS[name]["sha256"])
            require(value[group][name] == {
                "original_sha256": original,
                "patched_sha256": patched,
            }, f"{group} hash mapping changed: {name}")
    files = {**current_files, **BARRY_PREDECESSORS}
    mappings = value["indentation_compatibility_experiment"]
    require(isinstance(mappings, dict) and set(mappings) == {INDENTATION_SOURCE},
            "unexpected indentation_compatibility_experiment files")
    require(INDENTATION_SOURCE in files, "missing indentation_compatibility_experiment inventory")
    require(mappings[INDENTATION_SOURCE] == {
        "original_bytes": INDENTATION_PREDECESSOR["bytes"],
        "original_sha256": INDENTATION_PREDECESSOR["sha256"],
        "patched_sha256": files[INDENTATION_SOURCE]["sha256"],
    } and type(mappings[INDENTATION_SOURCE].get("original_bytes")) is int,
            "indentation_compatibility_experiment hash mapping changed")
    local = value["local_sources"]
    require(isinstance(local, dict) and set(local) == {BYTE_SOURCE, BYTE_PARSER_SOURCE}, "unexpected local source files")
    require(set(local).isdisjoint(pristine), "local source claimed as upstream pristine")
    for name, expected in ((BYTE_SOURCE, RESOURCE_BYTE_SOURCE_SHA256),
                           (BYTE_PARSER_SOURCE, RESOURCE_PARSER_SOURCE_SHA256)):
        require(name in files, f"missing local source inventory: {name}")
        metadata = {**value["files"][name], "origin": "Ideomancer-authored", "license": "MIT"}
        if name == BYTE_SOURCE:
            metadata["previous_sha256"] = F1_BYTE_SOURCE_SHA256
        else:
            metadata["previous_sha256"] = BYTE_PARSER_SOURCE_SHA256
        require(local[name] == metadata, f"local source metadata or inventory mismatch: {name}")
        require(files[name]["sha256"] == expected, f"reviewed local source hash changed: {name}")
    mappings = value["resource_origin_experiment"]
    require(isinstance(mappings, dict) and set(mappings) == set(RESOURCE_FILES),
            "unexpected resource_origin_experiment files")
    for name in RESOURCE_FILES:
        require(name in files, f"missing resource_origin_experiment inventory: {name}")
        require(mappings[name] == {
            "original_bytes": RESOURCE_PREDECESSORS[name]["bytes"],
            "original_sha256": RESOURCE_PREDECESSORS[name]["sha256"],
            "patched_sha256": files[name]["sha256"],
        } and type(mappings[name].get("original_bytes")) is int,
                f"resource_origin_experiment hash mapping changed: {name}")
    mappings = value["barry_compatibility_experiment"]
    require(isinstance(mappings, dict) and set(mappings) == set(BARRY_FILES),
            "unexpected barry_compatibility_experiment files")
    for name in BARRY_FILES:
        require(name in current_files, f"missing barry_compatibility_experiment inventory: {name}")
        record = (STATEMENT_PRODUCTION_PREDECESSOR if name == STATEMENT_PRODUCTION_SOURCE
                  else NAMED_EXPRESSION_TARGET_PREDECESSORS.get(name, current_files[name]))
        require(mappings[name] == {
            "original_bytes": BARRY_PREDECESSORS[name]["bytes"],
            "original_sha256": BARRY_PREDECESSORS[name]["sha256"],
            "patched_sha256": record["sha256"],
        } and type(mappings[name].get("original_bytes")) is int,
                f"barry_compatibility_experiment hash mapping changed: {name}")
        require(record["sha256"] == BARRY_OUTPUT_SHA256[name],
                f"reviewed Barry source hash changed: {name}")
    mappings = value["named_expression_target_compatibility_experiment"]
    require(isinstance(mappings, dict) and set(mappings) == set(NAMED_EXPRESSION_TARGET_FILES),
            "unexpected named_expression_target_compatibility_experiment files")
    for name in NAMED_EXPRESSION_TARGET_FILES:
        require(name in current_files, f"missing named_expression_target_compatibility_experiment inventory: {name}")
        record = (GROUPING_PRECEDENCE_PREDECESSOR if name == GROUPING_PRECEDENCE_SOURCE
                  else current_files[name])
        require(mappings[name] == {
            "original_bytes": NAMED_EXPRESSION_TARGET_PREDECESSORS[name]["bytes"],
            "original_sha256": NAMED_EXPRESSION_TARGET_PREDECESSORS[name]["sha256"],
            "patched_sha256": record["sha256"],
        } and type(mappings[name].get("original_bytes")) is int,
                f"named_expression_target_compatibility_experiment hash mapping changed: {name}")
        require(record["sha256"] == NAMED_EXPRESSION_TARGET_OUTPUT_SHA256[name],
                f"reviewed named-expression target source hash changed: {name}")
    mappings = value["pattern_production_compatibility_experiment"]
    require(isinstance(mappings, dict) and set(mappings) == {PATTERN_PRODUCTION_SOURCE},
            "unexpected pattern_production_compatibility_experiment files")
    require(PATTERN_PRODUCTION_SOURCE in current_files,
            "missing pattern_production_compatibility_experiment inventory")
    require(mappings[PATTERN_PRODUCTION_SOURCE] == {
        "original_bytes": PATTERN_PRODUCTION_PREDECESSOR["bytes"],
        "original_sha256": PATTERN_PRODUCTION_PREDECESSOR["sha256"],
        "patched_sha256": current_files[PATTERN_PRODUCTION_SOURCE]["sha256"],
    } and type(mappings[PATTERN_PRODUCTION_SOURCE].get("original_bytes")) is int,
            "pattern_production_compatibility_experiment hash mapping changed")
    require(current_files[PATTERN_PRODUCTION_SOURCE]["sha256"] == PATTERN_PRODUCTION_OUTPUT_SHA256,
            "reviewed pattern-production source hash changed")
    mappings = value["statement_production_compatibility_experiment"]
    require(isinstance(mappings, dict) and set(mappings) == {STATEMENT_PRODUCTION_SOURCE},
            "unexpected statement_production_compatibility_experiment files")
    require(STATEMENT_PRODUCTION_SOURCE in current_files,
            "missing statement_production_compatibility_experiment inventory")
    require(mappings[STATEMENT_PRODUCTION_SOURCE] == {
        "original_bytes": STATEMENT_PRODUCTION_PREDECESSOR["bytes"],
        "original_sha256": STATEMENT_PRODUCTION_PREDECESSOR["sha256"],
        "patched_sha256": current_files[STATEMENT_PRODUCTION_SOURCE]["sha256"],
    } and type(mappings[STATEMENT_PRODUCTION_SOURCE].get("original_bytes")) is int,
            "statement_production_compatibility_experiment hash mapping changed")
    require(current_files[STATEMENT_PRODUCTION_SOURCE]["sha256"] == STATEMENT_PRODUCTION_OUTPUT_SHA256,
            "reviewed statement-production source hash changed")
    mappings = value["grouping_precedence_compatibility_experiment"]
    require(isinstance(mappings, dict) and set(mappings) == {GROUPING_PRECEDENCE_SOURCE},
            "unexpected grouping_precedence_compatibility_experiment files")
    require(GROUPING_PRECEDENCE_SOURCE in current_files,
            "missing grouping_precedence_compatibility_experiment inventory")
    require(mappings[GROUPING_PRECEDENCE_SOURCE] == {
        "original_bytes": GROUPING_PRECEDENCE_PREDECESSOR["bytes"],
        "original_sha256": GROUPING_PRECEDENCE_PREDECESSOR["sha256"],
        "patched_sha256": NESTED_STAR_EXPRESSION_PREDECESSOR["sha256"],
    } and type(mappings[GROUPING_PRECEDENCE_SOURCE].get("original_bytes")) is int,
            "grouping_precedence_compatibility_experiment hash mapping changed")
    require(NESTED_STAR_EXPRESSION_PREDECESSOR["sha256"] == GROUPING_PRECEDENCE_OUTPUT_SHA256,
            "reviewed grouping-precedence source hash changed")
    mappings = value["nested_star_expression_compatibility_experiment"]
    require(isinstance(mappings, dict) and set(mappings) == {NESTED_STAR_EXPRESSION_SOURCE},
            "unexpected nested_star_expression_compatibility_experiment files")
    require(NESTED_STAR_EXPRESSION_SOURCE in current_files,
            "missing nested_star_expression_compatibility_experiment inventory")
    require(mappings[NESTED_STAR_EXPRESSION_SOURCE] == {
        "original_bytes": NESTED_STAR_EXPRESSION_PREDECESSOR["bytes"],
        "original_sha256": NESTED_STAR_EXPRESSION_PREDECESSOR["sha256"],
        "patched_sha256": current_files[NESTED_STAR_EXPRESSION_SOURCE]["sha256"],
    } and type(mappings[NESTED_STAR_EXPRESSION_SOURCE].get("original_bytes")) is int,
            "nested_star_expression_compatibility_experiment hash mapping changed")
    require(current_files[NESTED_STAR_EXPRESSION_SOURCE]["sha256"] == NESTED_STAR_EXPRESSION_OUTPUT_SHA256,
            "reviewed nested-star expression source hash changed")
    files = schema22_files
    mappings = value["native_parser_reuse_experiment"]
    require(isinstance(mappings, dict) and tuple(mappings) == NATIVE_PARSER_REUSE_FILES,
            "unexpected native parser reuse files/order")
    for name in NATIVE_PARSER_REUSE_FILES:
        require(name in files, f"missing native parser reuse inventory: {name}")
        before = NATIVE_PARSER_REUSE_PREDECESSORS[name]
        require(mappings[name] == {
            "original_bytes": before["bytes"], "original_sha256": before["sha256"],
            "patched_sha256": NATIVE_PARSER_REUSE_OUTPUTS[name]["sha256"],
        } and type(mappings[name].get("original_bytes")) is int,
                f"native parser reuse hash mapping changed: {name}")
        require(files[name] == NATIVE_PARSER_REUSE_OUTPUTS[name],
                f"reviewed native parser reuse output changed: {name}")
    files = value["files"]
    mappings = value["practical_construction_experiment"]
    require(isinstance(mappings, dict) and tuple(mappings) == PRACTICAL_CONSTRUCTION_FILES,
            "unexpected practical construction files/order")
    for name in PRACTICAL_CONSTRUCTION_FILES:
        require(name in files, f"missing practical construction inventory: {name}")
        before = PRACTICAL_CONSTRUCTION_PREDECESSORS[name]
        require(mappings[name] == {
            "original_bytes": before["bytes"], "original_sha256": before["sha256"],
            "patched_sha256": PRACTICAL_CONSTRUCTION_OUTPUTS[name]["sha256"],
        } and type(mappings[name].get("original_bytes")) is int,
                f"practical construction hash mapping changed: {name}")
        require(files[name] == PRACTICAL_CONSTRUCTION_OUTPUTS[name],
                f"reviewed practical construction output changed: {name}")
    require({name for name in files if "/src/" in name} == set(pristine) | set(local), "source set changed")
    require({name for name in pristine if files[name] != pristine[name]}
            == set(POLICY_FILES) | set(BYTE_LEXER_FILES) | set(BYTE_PARSER_FILES), "modified upstream source set changed")
    for name, expected in (("patches/ast-only-policy.patch", POLICY_PATCH_SHA256),
                           ("patches/byte-lexer-experiment.patch", BYTE_PATCH_SHA256),
                           ("patches/byte-parser-experiment.patch", BYTE_PARSER_PATCH_SHA256),
                           (ARGUMENT_PATCH, ARGUMENT_PATCH_SHA256),
                           (PARAMETER_PATCH, PARAMETER_PATCH_SHA256),
                           (DECORATOR_PATCH, DECORATOR_PATCH_SHA256),
                           (SEQUENCE_PATCH, SEQUENCE_PATCH_SHA256),
                           (SUITE_PATCH, SUITE_PATCH_SHA256),
                            (MATCH_CASE_PATCH, MATCH_CASE_PATCH_SHA256),
                             (DICTIONARY_ITEM_PATCH, DICTIONARY_ITEM_PATCH_SHA256),
                              (FUNCTION_FIELD_PATCH, FUNCTION_FIELD_PATCH_SHA256),
                               (PLAIN_NAME_FIRST_CALL_PATCH, PLAIN_NAME_FIRST_CALL_PATCH_SHA256),
                                (CLASS_FIELD_PATCH, CLASS_FIELD_PATCH_SHA256),
                                 (RESOURCE_PATCH, RESOURCE_PATCH_SHA256),
                                  (INDENTATION_PATCH, INDENTATION_PATCH_SHA256),
                                   (BARRY_PATCH, BARRY_PATCH_SHA256),
                                    (NAMED_EXPRESSION_TARGET_PATCH, NAMED_EXPRESSION_TARGET_PATCH_SHA256),
                                     (PATTERN_PRODUCTION_PATCH, PATTERN_PRODUCTION_PATCH_SHA256),
                                      (STATEMENT_PRODUCTION_PATCH, STATEMENT_PRODUCTION_PATCH_SHA256),
                                       (GROUPING_PRECEDENCE_PATCH, GROUPING_PRECEDENCE_PATCH_SHA256),
                                        (NESTED_STAR_EXPRESSION_PATCH, NESTED_STAR_EXPRESSION_PATCH_SHA256),
                                         (NATIVE_PARSER_REUSE_PATCH, NATIVE_PARSER_REUSE_PATCH_SHA256),
                                         (PRACTICAL_CONSTRUCTION_PATCH, PRACTICAL_CONSTRUCTION_PATCH_SHA256)):
        require(name in files and files[name]["sha256"] == expected, f"reviewed patch hash changed: {name}")
    require(len(files) == 108, "unexpected reviewed file count")
    # Pin the whole reviewed inventory, not hashes supplied by a mutable sidecar.
    require(digest(data) == PROVENANCE_SHA256, "reviewed provenance digest changed")
    return value


def validate_inventory(root, records):
    """Reject extra/missing files AND directories, links and special entries."""
    # The separately pinned sidecar is not one of the 108 inventory records.
    validate_records({name: item for name, item in records.items() if name != "provenance.json"})
    if "provenance.json" in records:
        validate_records({"provenance.json": records["provenance.json"]})
    require(sum(item["bytes"] for item in records.values()) <= MAX_TOTAL_BYTES,
            "inventory exceeds byte bound")
    require(not root.is_symlink() and root.is_dir(), "vendor root is not a real directory")
    directories = set()
    for name in records:
        directories.update(p.as_posix() for p in PurePosixPath(name).parents if p.as_posix() != ".")
    actual = set()
    pending = [root]
    while pending:
        directory = pending.pop()
        with os.scandir(directory) as entries:
            for entry in entries:
                path = Path(entry.path)
                name = path.relative_to(root).as_posix()
                mode = entry.stat(follow_symlinks=False).st_mode
                require(not stat.S_ISLNK(mode), f"symlink is forbidden: {name}")
                if stat.S_ISDIR(mode):
                    require(name in directories, f"extra directory: {name}")
                    pending.append(path)
                else:
                    require(stat.S_ISREG(mode), f"special file is forbidden: {name}")
                    require(name in records, f"extra file: {name}")
                    expected = records[name]
                    require(entry.stat(follow_symlinks=False).st_size == expected["bytes"], f"size mismatch: {name}")
                    data = path.read_bytes()
                    require(len(data) == expected["bytes"] and digest(data) == expected["sha256"], f"hash mismatch: {name}")
                    actual.add(name)
    require(actual == set(records), f"missing files: {sorted(set(records) - actual)}")


def validate_manifest(data, name, crate, root):
    """Exact reviewed manifest semantics; no workspace/feature/Git escape hatch."""
    require(name in LOCAL, f"unknown local crate: {name}")
    manifest = tomllib.loads(data.decode("utf-8"))
    authors = ["Charlie Marsh <charlie.r.marsh@gmail.com>"]
    if name == "ruff_python_parser":
        authors.append("RustPython Team")
    expected = {
        "package": {
            "name": name, "version": "0.0.0", "publish": False, "authors": authors,
            "edition": "2024", "rust-version": "1.85",
            "homepage": "https://docs.astral.sh/ruff",
            "documentation": "https://docs.astral.sh/ruff",
            "repository": "https://github.com/astral-sh/ruff", "license": "MIT",
            "license-file": "../../LICENSE", "autobins": False, "autoexamples": False,
            "autotests": False, "autobenches": False,
        },
        "lib": {"test": False, "doctest": False, "bench": False},
        "dependencies": {**REGISTRY[name], **{dep: {"path": f"../{dep}"} for dep in LOCAL[name]}},
        "lints": {"rust": {"unexpected_cfgs": {"level": "warn", "check-cfg": [
            "cfg(fuzzing)", "cfg(codspeed)", *EXCLUDED_FEATURES.get(name, ()),
        ]}}},
    }
    require(manifest == expected, f"manifest differs from reviewed dependency/target/feature policy: {name}")
    for dependency in LOCAL[name]:
        path = (crate / manifest["dependencies"][dependency]["path"]).resolve()
        require(path == (root / "crates" / dependency).resolve() and path.is_relative_to(root.resolve()),
                f"local dependency escapes vendor: {name} -> {dependency}")
    require((crate / manifest["package"]["license-file"]).resolve() == (root / "LICENSE").resolve(),
            f"license path escapes vendor: {name}")


def reverse_policy_patch(patch, sources):
    """Reverse exact unified hunks without fuzz or external patch execution."""
    lines = patch.splitlines(keepends=True)
    i = 0
    restored = {}
    while i < len(lines):
        require(lines[i].startswith("--- a/"), "invalid policy patch header")
        name = lines[i][6:].rstrip("\n")
        safe_path(name)
        require(name in sources and name not in restored, "unexpected policy patch path")
        require(i + 1 < len(lines) and lines[i + 1] == f"+++ b/{name}\n", "mismatched policy patch path")
        i += 2
        current = sources[name].decode("utf-8").splitlines(keepends=True)
        output = []
        cursor = 0
        hunks = 0
        while i < len(lines) and lines[i].startswith("@@ "):
            match = re.fullmatch(r"@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@\n", lines[i])
            require(match is not None, "invalid policy hunk")
            old_start, old_count, new_start, new_count = (
                int(value) if value is not None else 1 for value in match.groups()
            )
            # Empty unified ranges identify the preceding line, not the first line.
            start = new_start - (new_count != 0)
            require(cursor <= start <= len(current), "overlapping/out-of-range policy hunk")
            output.extend(current[cursor:start])
            cursor = start
            require(old_start == len(output) + (old_count != 0), "incorrect original policy hunk offset")
            i += 1
            old_used = new_used = 0
            while i < len(lines) and not lines[i].startswith(("@@ ", "--- a/")):
                line = lines[i]
                require(line[:1] in (" ", "+", "-"), "invalid policy hunk line")
                content = line[1:]
                if line[0] in (" ", "+"):
                    require(cursor < len(current) and current[cursor] == content, "policy hunk content mismatch")
                    cursor += 1
                    new_used += 1
                if line[0] in (" ", "-"):
                    output.append(content)
                    old_used += 1
                i += 1
            require((old_used, new_used) == (old_count, new_count), "policy hunk count mismatch")
            hunks += 1
        require(hunks > 0, "policy patch has no hunks")
        output.extend(current[cursor:])
        restored[name] = "".join(output).encode()
    require(set(restored) == set(sources), "missing policy patch file")
    return restored


def apply_policy(options, expression, statement, pattern):
    """Model only the reviewed edits on the four pristine named sources."""
    def replace_once(source, old, new):
        require(source.count(old) == 1, "expected policy edit locus changed")
        return source.replace(old, new, 1)

    options = replace_once(options, b"    pub(crate) target_version: PythonVersion,\n", b"""    pub(crate) target_version: PythonVersion,
    /// Omit only duplicate keyword argument validation; retain all syntax diagnostics.
    pub(crate) ast_only: bool,
""")
    options = replace_once(options, b"impl ParseOptions {\n", b"""impl ParseOptions {
    /// Omit duplicate call and class-header keyword validation when enabled.
    ///
    /// Defaults to false. This is not a general AST-versus-compiler semantic mode.
    /// Both ordinary and unsupported-version errors must still be checked before AST use.
    #[must_use]
    pub fn with_ast_only(mut self, ast_only: bool) -> Self {
        self.ast_only = ast_only;
        self
    }

""")
    require(options.count(b"            target_version: PythonVersion::default(),\n") == 2,
            "expected policy constructor loci changed")
    options = options.replace(b"            target_version: PythonVersion::default(),\n",
                              b"            target_version: PythonVersion::default(),\n            ast_only: false,\n")
    expression = replace_once(expression, b"if !all_arg_names.insert(arg_name) {",
                              b"if !self.options.ast_only && !all_arg_names.insert(arg_name) {")
    for token, fixture in ((b"Star", b"type_param_type_var_tuple_bound"),
                           (b"DoubleStar", b"type_param_param_spec_bound")):
        locus = b"if self.eat(TokenKind::" + token + b") {\n            let name = self.parse_identifier();\n\n"
        statement = replace_once(statement, locus, locus + b"            let equal_token_start = self.node_start();\n")
        locus = b"            // test_err " + fixture + b"\n"
        statement = replace_once(statement, locus, b"""            if default.is_some() {
                self.add_unsupported_syntax_error(
                    UnsupportedSyntaxErrorKind::TypeParamDefault,
                    self.node_range(equal_token_start),
                );
            }

""" + locus)
    for token_set in (b"PATTERN_START_SET", b"MAPPING_PATTERN_START_SET"):
        pattern = replace_once(pattern,
                               b"        self.at_ts(" + token_set + b") || self.at_soft_keyword()\n",
                               b"        self.at_ts(" + token_set + b")\n"
                               b"            || self.at_soft_keyword()\n"
                               b"            || (self.options.ast_only && self.at(TokenKind::FStringStart))\n")
    pattern = replace_once(pattern,
                           b"            self.at(parentheses.closing_kind()) || self.peek() == parentheses.closing_kind()\n",
                           b"            self.at(parentheses.closing_kind())\n"
                           b"                || (self.at(TokenKind::Comma) && self.peek() == parentheses.closing_kind())\n")
    return options, expression, statement, pattern


def validate_policy(sources, originals):
    require(set(sources) == set(originals) == set(POLICY_FILES), "unexpected policy source files")
    expected = apply_policy(*(originals[name] for name in POLICY_FILES))
    require(tuple(sources[name] for name in POLICY_FILES) == expected, "source differs from exact reviewed policy edits")
    options, expression = (sources[name] for name in POLICY_FILES[:2])
    require(options.count(b"ast_only: false,") == 2, "both policy constructors must default false")
    require(b"pub(crate) ast_only: bool," in options, "missing narrow policy field")
    require(b"pub fn with_ast_only(mut self, ast_only: bool) -> Self" in options, "missing explicit policy builder")
    require(b"self.ast_only = ast_only;" in options, "policy builder does not select policy")
    require(expression.count(b"if !self.options.ast_only && !all_arg_names.insert(arg_name) {") == 1,
            "duplicate-keyword diagnostic must be guarded before emission")


def reverse_parser_patch(patch, sources, mappings):
    """Restore the post-policy state before any old-policy reversal is allowed."""
    require(set(sources) == set(mappings) == set(BYTE_PARSER_FILES), "unexpected parser source files")
    for name, content in sources.items():
        require(digest(content) == mappings[name]["patched_sha256"], f"parser output source mismatch: {name}")
    intermediate = reverse_policy_patch(patch, sources)
    for name, content in intermediate.items():
        require(digest(content) == mappings[name]["original_sha256"], f"parser intermediate source mismatch: {name}")
    return intermediate


def reverse_argument_patch(patch, sources, mappings):
    """Remove only the named F3c1 layer and restore all three frozen F2 records."""
    require(set(sources) == set(mappings) == set(ARGUMENT_FILES), "unexpected argument source files")
    for name, content in sources.items():
        require(digest(content) == mappings[name]["patched_sha256"], f"argument output source mismatch: {name}")
        require(mappings[name]["original_sha256"] == F2_PREDECESSORS[name]["sha256"],
                f"argument F2 mapping mismatch: {name}")
    intermediate = reverse_policy_patch(patch, sources)
    for name, content in intermediate.items():
        require({"bytes": len(content), "sha256": digest(content)} == F2_PREDECESSORS[name],
                f"argument F2 predecessor mismatch: {name}")
    return intermediate


def reverse_parameter_patch(patch, sources, mappings):
    """Remove only F3c2, including authored evolution, before the frozen layers."""
    require(set(sources) == set(mappings) == set(PARAMETER_FILES), "unexpected parameter source files")
    for name, content in sources.items():
        require(set(mappings[name]) == {"original_bytes", "original_sha256", "patched_sha256"},
                f"parameter F3c1 mapping mismatch: {name}")
        require(digest(content) == mappings[name]["patched_sha256"], f"parameter output source mismatch: {name}")
        require(type(mappings[name]["original_bytes"]) is int and {
            "bytes": mappings[name]["original_bytes"], "sha256": mappings[name]["original_sha256"],
        } == F3C1_PREDECESSORS[name], f"parameter F3c1 mapping mismatch: {name}")
    intermediate = reverse_policy_patch(patch, sources)
    for name, content in intermediate.items():
        require({"bytes": len(content), "sha256": digest(content)} == F3C1_PREDECESSORS[name],
                f"parameter F3c1 predecessor mismatch: {name}")
    return intermediate


def reverse_decorator_patch(patch, sources, mappings):
    """Remove only F3c3 and restore all three frozen F3c2 hashes and byte counts."""
    require(set(sources) == set(mappings) == set(DECORATOR_FILES), "unexpected decorator source files")
    for name, content in sources.items():
        require(set(mappings[name]) == {"original_bytes", "original_sha256", "patched_sha256"},
                f"decorator F3c2 mapping mismatch: {name}")
        require(digest(content) == mappings[name]["patched_sha256"], f"decorator output source mismatch: {name}")
        require(type(mappings[name]["original_bytes"]) is int and {
            "bytes": mappings[name]["original_bytes"], "sha256": mappings[name]["original_sha256"],
        } == F3C2_PREDECESSORS[name], f"decorator F3c2 mapping mismatch: {name}")
    intermediate = reverse_policy_patch(patch, sources)
    for name, content in intermediate.items():
        require({"bytes": len(content), "sha256": digest(content)} == F3C2_PREDECESSORS[name],
                f"decorator F3c2 predecessor mismatch: {name}")
    return intermediate


def reverse_sequence_patch(patch, sources, mappings):
    """Remove only F3c4 and restore all three frozen F3c3 hashes and byte counts."""
    require(set(sources) == set(mappings) == set(SEQUENCE_FILES), "unexpected sequence source files")
    for name, content in sources.items():
        require(set(mappings[name]) == {"original_bytes", "original_sha256", "patched_sha256"},
                f"sequence F3c3 mapping mismatch: {name}")
        require(digest(content) == mappings[name]["patched_sha256"], f"sequence output source mismatch: {name}")
        require(type(mappings[name]["original_bytes"]) is int and {
            "bytes": mappings[name]["original_bytes"], "sha256": mappings[name]["original_sha256"],
        } == F3C3_PREDECESSORS[name], f"sequence F3c3 mapping mismatch: {name}")
    intermediate = reverse_policy_patch(patch, sources)
    for name, content in intermediate.items():
        require({"bytes": len(content), "sha256": digest(content)} == F3C3_PREDECESSORS[name],
                f"sequence F3c3 predecessor mismatch: {name}")
    return intermediate


def reverse_suite_patch(patch, sources, mappings):
    """Remove only F3c5 and restore the frozen F3c4 working-tree hashes and sizes."""
    require(set(sources) == set(mappings) == set(SUITE_FILES), "unexpected suite source files")
    for name, content in sources.items():
        require(set(mappings[name]) == {"original_bytes", "original_sha256", "patched_sha256"},
                f"suite F3c4 mapping mismatch: {name}")
        require(digest(content) == mappings[name]["patched_sha256"], f"suite output source mismatch: {name}")
        require(type(mappings[name]["original_bytes"]) is int and {
            "bytes": mappings[name]["original_bytes"], "sha256": mappings[name]["original_sha256"],
        } == F3C4_PREDECESSORS[name], f"suite F3c4 mapping mismatch: {name}")
    intermediate = reverse_policy_patch(patch, sources)
    for name, content in intermediate.items():
        require({"bytes": len(content), "sha256": digest(content)} == F3C4_PREDECESSORS[name],
                f"suite F3c4 predecessor mismatch: {name}")
    return intermediate


def reverse_match_case_patch(patch, sources, mappings):
    """Remove only F3c6 and restore all three frozen F3c5 hashes and byte counts."""
    require(set(sources) == set(mappings) == set(MATCH_CASE_FILES), "unexpected match-case source files")
    for name, content in sources.items():
        require(set(mappings[name]) == {"original_bytes", "original_sha256", "patched_sha256"},
                f"match-case F3c5 mapping mismatch: {name}")
        require(digest(content) == mappings[name]["patched_sha256"], f"match-case output source mismatch: {name}")
        require(type(mappings[name]["original_bytes"]) is int and {
            "bytes": mappings[name]["original_bytes"], "sha256": mappings[name]["original_sha256"],
        } == F3C5_PREDECESSORS[name], f"match-case F3c5 mapping mismatch: {name}")
    intermediate = reverse_policy_patch(patch, sources)
    for name, content in intermediate.items():
        require({"bytes": len(content), "sha256": digest(content)} == F3C5_PREDECESSORS[name],
                f"match-case F3c5 predecessor mismatch: {name}")
    return intermediate


def reverse_dictionary_item_patch(patch, sources, mappings):
    """Remove only F3c7 and restore all three frozen F3c6 hashes and byte counts."""
    require(set(sources) == set(mappings) == set(DICTIONARY_ITEM_FILES), "unexpected dictionary-item source files")
    for name, content in sources.items():
        require(set(mappings[name]) == {"original_bytes", "original_sha256", "patched_sha256"},
                f"dictionary-item F3c6 mapping mismatch: {name}")
        require(digest(content) == mappings[name]["patched_sha256"], f"dictionary-item output source mismatch: {name}")
        require(type(mappings[name]["original_bytes"]) is int and {
            "bytes": mappings[name]["original_bytes"], "sha256": mappings[name]["original_sha256"],
        } == F3C6_PREDECESSORS[name], f"dictionary-item F3c6 mapping mismatch: {name}")
    intermediate = reverse_policy_patch(patch, sources)
    for name, content in intermediate.items():
        require({"bytes": len(content), "sha256": digest(content)} == F3C6_PREDECESSORS[name],
                f"dictionary-item F3c6 predecessor mismatch: {name}")
    return intermediate


def reverse_function_field_patch(patch, sources, mappings):
    """Remove only F3c8 and restore the frozen F3c7 working-tree hashes and sizes."""
    require(set(sources) == set(mappings) == set(FUNCTION_FIELD_FILES), "unexpected function-field source files")
    for name, content in sources.items():
        require(set(mappings[name]) == {"original_bytes", "original_sha256", "patched_sha256"},
                f"function-field F3c7 mapping mismatch: {name}")
        require(digest(content) == mappings[name]["patched_sha256"], f"function-field output source mismatch: {name}")
        require(type(mappings[name]["original_bytes"]) is int and {
            "bytes": mappings[name]["original_bytes"], "sha256": mappings[name]["original_sha256"],
        } == F3C7_PREDECESSORS[name], f"function-field F3c7 mapping mismatch: {name}")
    intermediate = reverse_policy_patch(patch, sources)
    for name, content in intermediate.items():
        require({"bytes": len(content), "sha256": digest(content)} == F3C7_PREDECESSORS[name],
                f"function-field F3c7 predecessor mismatch: {name}")
    return intermediate


def reverse_plain_name_first_call_patch(patch, sources, mappings):
    """Remove only F3c9 and restore all three frozen F3c8 hashes and byte counts."""
    require(set(sources) == set(mappings) == set(PLAIN_NAME_FIRST_CALL_FILES),
            "unexpected plain-name-first-call source files")
    for name, content in sources.items():
        require(set(mappings[name]) == {"original_bytes", "original_sha256", "patched_sha256"},
                f"plain-name-first-call F3c8 mapping mismatch: {name}")
        require(digest(content) == mappings[name]["patched_sha256"],
                f"plain-name-first-call output source mismatch: {name}")
        require(type(mappings[name]["original_bytes"]) is int and {
            "bytes": mappings[name]["original_bytes"], "sha256": mappings[name]["original_sha256"],
        } == F3C8_PREDECESSORS[name], f"plain-name-first-call F3c8 mapping mismatch: {name}")
    intermediate = reverse_policy_patch(patch, sources)
    for name, content in intermediate.items():
        require({"bytes": len(content), "sha256": digest(content)} == F3C8_PREDECESSORS[name],
                f"plain-name-first-call F3c8 predecessor mismatch: {name}")
    return intermediate


def reverse_class_field_patch(patch, sources, mappings):
    """Remove only F3c10 and restore the frozen F3c9 working-tree hashes and sizes."""
    require(set(sources) == set(mappings) == set(CLASS_FIELD_FILES), "unexpected class-field source files")
    for name, content in sources.items():
        require(set(mappings[name]) == {"original_bytes", "original_sha256", "patched_sha256"},
                f"class-field F3c9 mapping mismatch: {name}")
        require(digest(content) == mappings[name]["patched_sha256"], f"class-field output source mismatch: {name}")
        require(type(mappings[name]["original_bytes"]) is int and {
            "bytes": mappings[name]["original_bytes"], "sha256": mappings[name]["original_sha256"],
        } == F3C9_PREDECESSORS[name], f"class-field F3c9 mapping mismatch: {name}")
    intermediate = reverse_policy_patch(patch, sources)
    for name, content in intermediate.items():
        require({"bytes": len(content), "sha256": digest(content)} == F3C9_PREDECESSORS[name],
                f"class-field F3c9 predecessor mismatch: {name}")
    return intermediate


def reverse_resource_patch(patch, sources, mappings):
    """Remove only patch 14 before any historical reversal; no fuzz or rebasing."""
    require(set(sources) == set(mappings) == set(RESOURCE_FILES), "unexpected resource source files")
    for name, content in sources.items():
        require(mappings[name] == {
            "original_bytes": RESOURCE_PREDECESSORS[name]["bytes"],
            "original_sha256": RESOURCE_PREDECESSORS[name]["sha256"],
            "patched_sha256": digest(content),
        } and type(mappings[name].get("original_bytes")) is int,
                f"resource output or predecessor mapping mismatch: {name}")
    restored = reverse_policy_patch(patch, sources)
    for name, content in restored.items():
        require({"bytes": len(content), "sha256": digest(content)} == RESOURCE_PREDECESSORS[name],
                f"resource schema-13 predecessor mismatch: {name}")
    return restored


def reverse_indentation_patch(patch, sources, mappings):
    """Remove only layer 15 and independently restore the frozen schema-14 input."""
    require(set(sources) == set(mappings) == {INDENTATION_SOURCE}, "unexpected indentation source files")
    content = sources[INDENTATION_SOURCE]
    require(mappings[INDENTATION_SOURCE] == {
        "original_bytes": INDENTATION_PREDECESSOR["bytes"],
        "original_sha256": INDENTATION_PREDECESSOR["sha256"],
        "patched_sha256": digest(content),
    } and type(mappings[INDENTATION_SOURCE].get("original_bytes")) is int,
            "indentation output or predecessor mapping mismatch")
    restored = reverse_policy_patch(patch, sources)
    content = restored[INDENTATION_SOURCE]
    require({"bytes": len(content), "sha256": digest(content)} == INDENTATION_PREDECESSOR,
            "indentation schema-14 predecessor mismatch")
    return restored


def reverse_barry_patch(patch, sources, mappings):
    """After layer 17, independently restore all four frozen schema-15 inputs."""
    require(set(sources) == set(mappings) == set(BARRY_FILES), "unexpected Barry source files")
    for name, content in sources.items():
        require(mappings[name] == {
            "original_bytes": BARRY_PREDECESSORS[name]["bytes"],
            "original_sha256": BARRY_PREDECESSORS[name]["sha256"],
            "patched_sha256": digest(content),
        } and type(mappings[name].get("original_bytes")) is int,
                f"Barry output or predecessor mapping mismatch: {name}")
    restored = reverse_policy_patch(patch, sources)
    for name, content in restored.items():
        require({"bytes": len(content), "sha256": digest(content)} == BARRY_PREDECESSORS[name],
                f"Barry schema-15 predecessor mismatch: {name}")
    return restored


def reverse_named_expression_target_patch(patch, sources, mappings):
    """After layer 18, restore both independently frozen schema-16 inputs."""
    require(set(sources) == set(mappings) == set(NAMED_EXPRESSION_TARGET_FILES),
            "unexpected named-expression target source files")
    for name, content in sources.items():
        require(mappings[name] == {
            "original_bytes": NAMED_EXPRESSION_TARGET_PREDECESSORS[name]["bytes"],
            "original_sha256": NAMED_EXPRESSION_TARGET_PREDECESSORS[name]["sha256"],
            "patched_sha256": digest(content),
        } and type(mappings[name].get("original_bytes")) is int,
                f"named-expression target output or predecessor mapping mismatch: {name}")
    restored = reverse_policy_patch(patch, sources)
    for name, content in restored.items():
        require({"bytes": len(content), "sha256": digest(content)} == NAMED_EXPRESSION_TARGET_PREDECESSORS[name],
                f"named-expression target schema-16 predecessor mismatch: {name}")
    return restored


def reverse_pattern_production_patch(patch, sources, mappings):
    """After layer 19, restore the independently frozen schema-17 input."""
    name = PATTERN_PRODUCTION_SOURCE
    require(set(sources) == set(mappings) == {name}, "unexpected pattern-production source files")
    require(mappings[name] == {
        "original_bytes": PATTERN_PRODUCTION_PREDECESSOR["bytes"],
        "original_sha256": PATTERN_PRODUCTION_PREDECESSOR["sha256"],
        "patched_sha256": digest(sources[name]),
    } and type(mappings[name].get("original_bytes")) is int,
            "pattern-production output or predecessor mapping mismatch")
    restored = reverse_policy_patch(patch, sources)
    content = restored[name]
    require({"bytes": len(content), "sha256": digest(content)} == PATTERN_PRODUCTION_PREDECESSOR,
            "pattern-production schema-17 predecessor mismatch")
    return restored


def reverse_statement_production_patch(patch, sources, mappings):
    """After layer 20, restore the independently frozen schema-18 input."""
    name = STATEMENT_PRODUCTION_SOURCE
    require(set(sources) == set(mappings) == {name}, "unexpected statement-production source files")
    require(mappings[name] == {
        "original_bytes": STATEMENT_PRODUCTION_PREDECESSOR["bytes"],
        "original_sha256": STATEMENT_PRODUCTION_PREDECESSOR["sha256"],
        "patched_sha256": digest(sources[name]),
    } and type(mappings[name].get("original_bytes")) is int,
            "statement-production output or predecessor mapping mismatch")
    restored = reverse_policy_patch(patch, sources)
    content = restored[name]
    require({"bytes": len(content), "sha256": digest(content)} == STATEMENT_PRODUCTION_PREDECESSOR,
            "statement-production schema-18 predecessor mismatch")
    return restored


def reverse_nested_star_expression_patch(patch, sources, mappings):
    """Remove layer 21 FIRST and restore the independently frozen schema-20 input."""
    name = NESTED_STAR_EXPRESSION_SOURCE
    require(set(sources) == set(mappings) == {name}, "unexpected nested-star expression source files")
    require(mappings[name] == {
        "original_bytes": NESTED_STAR_EXPRESSION_PREDECESSOR["bytes"],
        "original_sha256": NESTED_STAR_EXPRESSION_PREDECESSOR["sha256"],
        "patched_sha256": digest(sources[name]),
    } and type(mappings[name].get("original_bytes")) is int,
            "nested-star expression output or predecessor mapping mismatch")
    restored = reverse_policy_patch(patch, sources)
    content = restored[name]
    require({"bytes": len(content), "sha256": digest(content)} == NESTED_STAR_EXPRESSION_PREDECESSOR,
            "nested-star expression schema-20 predecessor mismatch")
    return restored


def reverse_grouping_precedence_patch(patch, sources, mappings):
    """Remove layer 20 after 21 and restore the independently frozen schema-19 input."""
    name = GROUPING_PRECEDENCE_SOURCE
    require(set(sources) == set(mappings) == {name}, "unexpected grouping-precedence source files")
    require(mappings[name] == {
        "original_bytes": GROUPING_PRECEDENCE_PREDECESSOR["bytes"],
        "original_sha256": GROUPING_PRECEDENCE_PREDECESSOR["sha256"],
        "patched_sha256": digest(sources[name]),
    } and type(mappings[name].get("original_bytes")) is int,
            "grouping-precedence output or predecessor mapping mismatch")
    restored = reverse_policy_patch(patch, sources)
    content = restored[name]
    require({"bytes": len(content), "sha256": digest(content)} == GROUPING_PRECEDENCE_PREDECESSOR,
            "grouping-precedence schema-19 predecessor mismatch")
    return restored


def reverse_native_parser_reuse_patch(patch, sources, mappings):
    """Reverse layer 22 FIRST, with independent input/output and canonical anchors."""
    require(set(sources) == set(NATIVE_PARSER_REUSE_FILES)
            and tuple(mappings) == NATIVE_PARSER_REUSE_FILES,
            "unexpected native parser reuse source files/order")
    for name in NATIVE_PARSER_REUSE_FILES:
        before = NATIVE_PARSER_REUSE_PREDECESSORS[name]
        after = NATIVE_PARSER_REUSE_OUTPUTS[name]
        require(mappings[name] == {
            "original_bytes": before["bytes"], "original_sha256": before["sha256"],
            "patched_sha256": after["sha256"],
        } and type(mappings[name].get("original_bytes")) is int,
                f"native parser reuse output or predecessor mapping mismatch: {name}")
        require({"bytes": len(sources[name]), "sha256": digest(sources[name])} == after,
                f"native parser reuse output mismatch: {name}")
    restored = reverse_policy_patch(patch, sources)
    for name, content in restored.items():
        require({"bytes": len(content), "sha256": digest(content)} == NATIVE_PARSER_REUSE_PREDECESSORS[name],
                f"native parser reuse schema-21 predecessor mismatch: {name}")
    canonical = "".join("".join(difflib.unified_diff(
        restored[name].decode("utf-8").splitlines(True), sources[name].decode("utf-8").splitlines(True),
        fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in NATIVE_PARSER_REUSE_FILES)
    require(patch == canonical and digest(patch.encode("utf-8")) == NATIVE_PARSER_REUSE_PATCH_SHA256,
            "native parser reuse canonical patch/order mismatch")
    return restored


def reverse_practical_construction_patch(patch, sources, mappings):
    """Restore ALL six schema-22 paths before any historical check/reversal."""
    require(set(sources) == set(PRACTICAL_CONSTRUCTION_FILES)
            and tuple(mappings) == PRACTICAL_CONSTRUCTION_FILES,
            "unexpected practical construction source files/order")
    for name in PRACTICAL_CONSTRUCTION_FILES:
        before = PRACTICAL_CONSTRUCTION_PREDECESSORS[name]
        after = PRACTICAL_CONSTRUCTION_OUTPUTS[name]
        require(mappings[name] == {
            "original_bytes": before["bytes"], "original_sha256": before["sha256"],
            "patched_sha256": after["sha256"],
        } and type(mappings[name].get("original_bytes")) is int,
                f"practical construction output or predecessor mapping mismatch: {name}")
        require({"bytes": len(sources[name]), "sha256": digest(sources[name])} == after,
                f"practical construction output mismatch: {name}")
    restored = reverse_policy_patch(patch, sources)
    for name, content in restored.items():
        require({"bytes": len(content), "sha256": digest(content)} == PRACTICAL_CONSTRUCTION_PREDECESSORS[name],
                f"practical construction schema-22 predecessor mismatch: {name}")
    canonical = "".join("".join(difflib.unified_diff(
        restored[name].decode("utf-8").splitlines(True), sources[name].decode("utf-8").splitlines(True),
        fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in PRACTICAL_CONSTRUCTION_FILES)
    require(patch == canonical and digest(patch.encode("utf-8")) == PRACTICAL_CONSTRUCTION_PATCH_SHA256,
            "practical construction canonical patch/order mismatch")
    return restored


def check_vendor(root):
    root = Path(root)
    require(not root.is_symlink() and not root.parent.is_symlink(), "symlink vendor boundary")
    path = root / "provenance.json"
    require(stat.S_ISREG(path.lstat().st_mode), "provenance is not a regular file")
    require(path.stat().st_size <= 128 * 1024, "provenance exceeds byte bound")
    data = path.read_bytes()
    provenance = parse_provenance(data)
    files = {**provenance["files"], "provenance.json": {"bytes": len(data), "sha256": digest(data)}}
    validate_inventory(root, files)
    pristine = provenance["pristine_sources"]
    schema22 = reverse_practical_construction_patch(
        (root / PRACTICAL_CONSTRUCTION_PATCH).read_bytes().decode("utf-8"),
        {name: (root / name).read_bytes() for name in PRACTICAL_CONSTRUCTION_FILES},
        provenance["practical_construction_experiment"])

    def schema22_source(name):
        return schema22[name] if name in schema22 else (root / name).read_bytes()

    schema21 = reverse_native_parser_reuse_patch(
        (root / NATIVE_PARSER_REUSE_PATCH).read_bytes().decode("utf-8"),
        {name: schema22_source(name) for name in NATIVE_PARSER_REUSE_FILES},
        provenance["native_parser_reuse_experiment"])

    def schema21_source(name):
        return schema21[name] if name in schema21 else schema22_source(name)

    nested_star_expression_inputs = reverse_nested_star_expression_patch(
        (root / NESTED_STAR_EXPRESSION_PATCH).read_bytes().decode("utf-8"),
        {NESTED_STAR_EXPRESSION_SOURCE: schema21_source(NESTED_STAR_EXPRESSION_SOURCE)},
        provenance["nested_star_expression_compatibility_experiment"])
    grouping_precedence_inputs = reverse_grouping_precedence_patch(
        (root / GROUPING_PRECEDENCE_PATCH).read_bytes().decode("utf-8"),
        {GROUPING_PRECEDENCE_SOURCE: nested_star_expression_inputs[GROUPING_PRECEDENCE_SOURCE]},
        provenance["grouping_precedence_compatibility_experiment"])
    statement_production_inputs = reverse_statement_production_patch(
        (root / STATEMENT_PRODUCTION_PATCH).read_bytes().decode("utf-8"),
        {STATEMENT_PRODUCTION_SOURCE: schema21_source(STATEMENT_PRODUCTION_SOURCE)},
        provenance["statement_production_compatibility_experiment"])
    pattern_production_inputs = reverse_pattern_production_patch(
        (root / PATTERN_PRODUCTION_PATCH).read_bytes().decode("utf-8"),
        {PATTERN_PRODUCTION_SOURCE: schema21_source(PATTERN_PRODUCTION_SOURCE)},
        provenance["pattern_production_compatibility_experiment"])
    named_expression_target_inputs = reverse_named_expression_target_patch(
        (root / NAMED_EXPRESSION_TARGET_PATCH).read_bytes().decode("utf-8"),
        {name: grouping_precedence_inputs[name] if name in grouping_precedence_inputs
         else schema21_source(name) for name in NAMED_EXPRESSION_TARGET_FILES},
        provenance["named_expression_target_compatibility_experiment"])
    barry_inputs = reverse_barry_patch(
        (root / BARRY_PATCH).read_bytes().decode("utf-8"),
        {name: named_expression_target_inputs[name] if name in named_expression_target_inputs
         else statement_production_inputs[name] if name in statement_production_inputs
         else schema21_source(name) for name in BARRY_FILES},
        provenance["barry_compatibility_experiment"])
    indentation_inputs = reverse_indentation_patch(
        (root / INDENTATION_PATCH).read_bytes().decode("utf-8"),
        {INDENTATION_SOURCE: schema21_source(INDENTATION_SOURCE)},
        provenance["indentation_compatibility_experiment"])
    resource_inputs = reverse_resource_patch(
        (root / RESOURCE_PATCH).read_bytes().decode("utf-8"),
        {name: barry_inputs[name] if name in barry_inputs else schema21_source(name)
         for name in RESOURCE_FILES},
        provenance["resource_origin_experiment"])

    def historical_source(name):
        if name in pattern_production_inputs:
            return pattern_production_inputs[name]
        if name in indentation_inputs:
            return indentation_inputs[name]
        if name in resource_inputs:
            return resource_inputs[name]
        return barry_inputs[name] if name in barry_inputs else schema21_source(name)

    f3c9 = reverse_class_field_patch(
        (root / CLASS_FIELD_PATCH).read_bytes().decode("utf-8"),
        {name: historical_source(name) for name in CLASS_FIELD_FILES},
        provenance["class_field_construction_experiment"])
    f3c8 = reverse_plain_name_first_call_patch(
        (root / PLAIN_NAME_FIRST_CALL_PATCH).read_bytes().decode("utf-8"),
        {name: f3c9[name] if name in f3c9 else historical_source(name) for name in PLAIN_NAME_FIRST_CALL_FILES},
        provenance["plain_name_first_call_construction_experiment"])
    restored = {**f3c9, **f3c8}
    f3c7 = reverse_function_field_patch(
        (root / FUNCTION_FIELD_PATCH).read_bytes().decode("utf-8"),
        {name: restored[name] for name in FUNCTION_FIELD_FILES},
        provenance["function_field_construction_experiment"])
    f3c6 = reverse_dictionary_item_patch(
        (root / DICTIONARY_ITEM_PATCH).read_bytes().decode("utf-8"),
        {name: f3c7[name] if name in f3c7 else f3c8[name] for name in DICTIONARY_ITEM_FILES},
        provenance["dictionary_item_construction_experiment"])
    restored = {**f3c7, **f3c6}
    f3c5 = reverse_match_case_patch(
        (root / MATCH_CASE_PATCH).read_bytes().decode("utf-8"),
        {name: restored[name] for name in MATCH_CASE_FILES},
        provenance["match_case_construction_experiment"])
    f3c4 = reverse_suite_patch(
        (root / SUITE_PATCH).read_bytes().decode("utf-8"),
        {name: f3c5[name] for name in SUITE_FILES},
        provenance["suite_construction_experiment"])
    f3c3 = reverse_sequence_patch(
        (root / SEQUENCE_PATCH).read_bytes().decode("utf-8"),
        {name: f3c4[name] if name in f3c4 else f3c6[name] for name in SEQUENCE_FILES},
        provenance["sequence_construction_experiment"])
    restored = {**f3c4, **f3c3}
    f3c2 = reverse_decorator_patch(
        (root / DECORATOR_PATCH).read_bytes().decode("utf-8"),
        {name: restored[name] for name in DECORATOR_FILES},
        provenance["decorator_construction_experiment"])
    f3c1 = reverse_parameter_patch(
        (root / PARAMETER_PATCH).read_bytes().decode("utf-8"),
        {name: f3c2[name] for name in PARAMETER_FILES},
        provenance["parameter_construction_experiment"])
    restored.update(f3c1)
    f2 = reverse_argument_patch(
        (root / ARGUMENT_PATCH).read_bytes().decode("utf-8"),
        {name: restored[name] for name in ARGUMENT_FILES},
        provenance["argument_construction_experiment"])
    restored.update(f2)
    parser_patched = {name: restored[name] if name in restored else historical_source(name)
                      for name in BYTE_PARSER_FILES}
    originals = reverse_parser_patch(
        (root / "patches/byte-parser-experiment.patch").read_bytes().decode("utf-8"),
        parser_patched, provenance["byte_parser_experiment"])
    patched = {name: originals[name] if name in originals else historical_source(name)
               for name in POLICY_FILES}
    policy_originals = reverse_policy_patch(
        (root / "patches/ast-only-policy.patch").read_bytes().decode("utf-8"), patched)
    validate_policy(patched, policy_originals)
    originals.update(policy_originals)
    byte_patched = {name: historical_source(name) for name in BYTE_LEXER_FILES}
    originals.update(reverse_policy_patch(
        (root / "patches/byte-lexer-experiment.patch").read_bytes().decode("utf-8"), byte_patched))
    for name, expected in pristine.items():
        content = originals[name] if name in originals else schema21_source(name)
        require(len(content) == expected["bytes"] and digest(content) == expected["sha256"], f"pristine source mismatch: {name}")
    for name in LOCAL:
        crate = root / "crates" / name
        validate_manifest((crate / "Cargo.toml").read_bytes(), name, crate, root)
    require(digest((root / "upstream/Cargo.lock").read_bytes()) == LOCK_SHA256, "upstream lock changed")
    return {"files": len(files), "bytes": sum(item["bytes"] for item in files.values()),
            "sources": len(pristine) + len(provenance["local_sources"]),
            "pristine_sources": len(pristine), "local_sources": len(provenance["local_sources"]),
            "modified_upstream_sources": len(originals),
            "unmodified_upstream_sources": len(pristine) - len(originals), "commit": COMMIT}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--vendor-root", type=Path, default=Path(__file__).resolve().parents[1] / "vendor" / "ruff")
    args = parser.parse_args(argv)
    try:
        result = check_vendor(args.vendor_root)
    except (OSError, ValueError, UnicodeError, TypeError, KeyError) as error:
        print(f"Ruff vendor verification failed: {error}", file=sys.stderr)
        return 1
    print(json.dumps(result, sort_keys=True))
    return 0


if __name__ == "__main__":
    sys.exit(main())
