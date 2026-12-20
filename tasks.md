# タスクボード

## 🧭 メタ情報
- プロジェクト: TRPG-JSON
- 最終更新: 2026-12-20 JST（T064 に拡張のサンプルとテストを追加、T065 を取り消し）
- 担当: kazuyasi（仕様・承認・git 操作）/ Claude（提案・実装・テスト）
- 状況: Phase 2.5 完了（T013-T027）。Phase 3 完了（T028-T037）。Phase 3.5 完了（T038-1/2/final）。Phase 3.6 完了（T038.6、T040、T040.5）。Phase 3.7 完了（T046、T047）。エラーメッセージの改善と統計コマンドにより UX の改善が完了。Phase 4 は進行中（T043、T048〜T054 は完了。T041、T042、T044、T045、T064 は未完了。T065 は取り消し）。ワークスペースのバージョン継承を設定済み。テストスイート: 全 441 件（core 267 + app 174）。

---

## 🔥 最優先
- 現在の最優先タスクはなし。次の候補は「進行中」の節を参照

## 🚧 進行中
- 進行中のタスクはなし
- 次の候補（Phase 4 内）: T056 で見つかったもののうち未完了の T057（T057b）。T042 は範囲の確認、T041 / T045 はデータ形式の決定が先
- Phase 4 の次の優先順位（2026-12-19 Operator）: 魔法の2系統が先、スキルと流派が後
   1. T064 拡張素材を持つレベル制の魔法
   2. T041a スキル / T041b 流派

---

## Backlog (Phase 3 - Spell System & CLI Enhancement)
- [x] T029 Sample spell data creation (JSON) — 2025-12-19
   - Created 9 sample spells covering different categories (MagicCat_1, MagicCat_2, MagicCat_3)
   - Validated against JSON schema - all compliant
   - Includes examples of all `kind` variants (value/value+/rank for Lv, value/value+ for MP)
   - Fixed: 「一瞬」 unit removal, 属性 値修正

- [x] T030 Spell query module (search by name/level/school) — 2025-12-19
   - Implemented spell_find_by_name(), spell_find_by_school(), spell_find_by_level()
   - Added spell_find_multi() for combined filters
   - Added spell_find_by_exact_name() for exact matching
   - 20 unit tests implemented and passing

- [x] T031 Spell I/O module (load multiple spell files) — 2025-12-19
   - Extended io.rs with load_spells_json_array() for single file loading
   - Implemented load_multiple_spells_json_arrays() for multiple files
   - Added save_spells_json_array_stdout() for output
   - 10 unit tests implemented and passing

- [x] T032 Spell CLI commands: find/list/palette — 2025-12-19
    - Implemented `gm spell find <name> [-l <level>] [-s <school>]` with multi-filter support
    - Implemented `gm spell list <pattern>` with name matching
    - Implemented `gm spell palette <name>` showing basic spell info
    - All commands working and tested; release build successful

- [x] T032.5a Chat palette specification review & revision — 2025-12-19
     - Reviewed and finalized specification in DESIGN_GUIDE.md (728-802行)
     - Clarified MP field structure: exactly one of value/value+/special exists
     - Marked {行使修正} as literal output for dicebot replacement
     - Kept field names in backticks untranslated per documentation rules
     - Confirmed input/output data remain in Japanese
     - All spell search commands (find/list/palette) verified working
     - Ready for T032.5b implementation planning

- [x] T032.5b Chat palette specification translation & implementation plan — 2025-12-19
      - Status: COMPLETE
      - Task: Translate finalized specification to implementation requirements
      - Output: Detailed implementation checklist covering:
        1. Data field extraction logic from Spell struct
        2. Conditional logic for補助フラグ (true/false branching)
        3. Output format generation (single-line format)
        4. Error handling for missing/invalid fields
      - Deliverable: Implementation plan document + unit test specifications (28 tests)
      - Documents Created:
        * SPELL_PALETTE_IMPLEMENTATION.md (8 parts: spec, checklist, error handling, tests)
        * SPELL_PALETTE_TESTS.md (28 tests across 8 categories with full specifications)



- [x] T036 Documentation: README.md update — 2025-12-19
      - Status: COMPLETE ✅
      - Task: Updated README.md with new command syntax and Spell Management section
      - Completed:
        * Refactored "Basic Commands" → "Basic Monster Commands" ✅
        * Updated all monster commands: `gm find` → `gm monster find`, etc. ✅
        * Added comprehensive "Spell Management" section ✅
        * Documented spell search commands (find/list/palette) with examples ✅
        * Documented spell palette output format (補助/通常 patterns) ✅
        * Explained magic category formatting rules ✅
        * Updated all export examples to `gm monster select` syntax ✅
      - Impact: README fully up-to-date with Phase 3 implementation

- [x] T036.5 Fix spell I/O multiple file loading tests — 2025-12-19
      - Status: COMPLETE ✅
      - Location: rust/core/src/io.rs (lines 746-821)
      - Fixed tests: 2 (test_load_multiple_spells_json_arrays, test_load_multiple_spells_json_arrays_with_empty_file)
      - Root cause: Test JSON used old field names (School/Lv/Target/Cost)
      - Solution: Updated test JSON data to match actual Spell struct definition
        1. Changed "School" → "category"
        2. Changed flat "Lv" → { "kind": "value", "value": N }
        3. Changed flat "MP"/"Cost" → { "kind": "value", "value": N }
        4. Changed "Target" → "対象" with proper nested structure
      - Test results: Both tests now PASS ✅
      - Release build: SUCCESS ✅
      - All I/O tests: 49/49 PASS ✅



- [x] T037 Commit spell system Phase 3 — 2025-12-27
     - Status: COMPLETE ✅
     - All spell functionality implemented and tested ✅
     - Documentation complete (README.md + DESIGN_GUIDE.md) ✅
     - All tests passing (221/221 core tests, 28/28 app tests) ✅
     - Release build successful ✅
     - Git commits: All Phase 3 and 3.5 changes committed and pushed to main
     - Final commit: "refactor(CLI): Remove legacy direct commands, require monster/spell subcommands" (a9bd604)

---

## ✅ Done (Recent 30)
- [x] T047 Statistics command: Dataset overview and distribution analysis — 2025-12-28
         - Description: Implemented dataset statistics commands for monsters and spells. Added stats.rs module with MonsterStats and SpellStats structs. Monster stats include level distribution (1-4/5-8/9-12/13-16/17+), category distribution (Top 5), and numeric field ranges (hit_rate, dodge, damage, armor, life/mental resistance). Spell stats include level distribution (1-5/6-10/11-15/16+), school distribution (Top 5), and level/rank type counts. Added gm monster stats and gm spell stats CLI commands. Implemented 8 comprehensive unit tests. Bonus: Configured workspace version inheritance for easier maintenance (version now managed in single location). All 291 tests passing (251 core + 40 app). Release build successful. Provides quick dataset overview and helps identify data coverage gaps.

- [x] T046 Error message improvements: Display applied filter conditions — 2025-12-28
         - Description: Enhanced error messages to display applied filter conditions for better debugging. Implemented format_spell_filter_conditions() and format_monster_filter_conditions() helper functions. Updated error handling in handle_spell_find_command(), handle_spell_list_command(), handle_spell_palette_command(), handle_monster_find_command(), handle_monster_list_command(), and handle_select_command(). Added 8 new unit tests (4 spell + 4 monster filter formatting tests). All 283 tests passing (243 core + 40 app). Release build successful. Error messages now show which filters were applied when no matches are found, significantly improving UX during data addition work.

- [x] T040.5 Spell schoolVariant/god query support: Implement advanced filtering — 2025-12-28
         - Description: Implemented schoolVariant and god filtering for spell queries with 16 new tests (12 unit + 4 integration). Added spell_find_by_school_variant() and spell_find_by_god() functions in query.rs. Extended spell_find_multi() from 5 to 7 parameters (added schoolVariant, god). Added -v/--school-variant and -g/--god CLI flags to spell find/palette commands. Updated README.md with comprehensive filter examples and options table. All 275 tests passing (243 core + 32 app). Release build successful. Completes DESIGN_GUIDE.md specification implementation.

- [x] T040 Spell level/rank query support: Implement rank-based filtering — 2025-12-27
         - Description: Implemented rank-based filtering for spell queries with 11 new unit tests. Added spell_find_by_rank(), extract_spell_rank(), has_rank_field() functions in query.rs. Extended spell_find_multi() to 5 parameters (added rank). Added -r (rank) CLI flag to spell find/palette commands with mutual exclusivity handling (level takes priority). Level filter (-l) searches Lv.kind: "value"/"value+" only. Rank filter (-r) searches Lv.kind: "rank" only. Added sample rank-based spells (RankMagic_Rank2, RankMagic_Rank3). All 231 tests passing (50 query + 28 app). Release build successful.


- [x] T038.6 Level/Rank/God field specification documentation — 2025-12-27
         - Description: Added comprehensive "Spell and Skill Data Structure Specification" section to DESIGN_GUIDE.md (lines 728-816). Documented Lv.kind variants (value/value+/rank) with query behavior, CLI flags, and use cases. Defined schoolVariant and god field query specifications with exact match semantics. Included examples with generic placeholders (神名) following data usage guidelines. Added Data Usage Guidelines section to AGENTS.md to prevent future copyright issues. Ready for T040 implementation.

- [x] T037 Commit spell system Phase 3 — 2025-12-27
         - Description: Final Phase 3 git commit. All spell system implementation, testing, and documentation complete. CLI refactored to require monster/spell subcommands. Legacy direct commands removed. All 221 core tests + 28 app tests passing. Changes pushed to main branch. Phase 3 fully deployed.

- [x] T038 Spell palette: Multi-filter output with integrated select functionality — 2025-12-19
         - Description: Complete redesign of `gm spell palette` command. Removed mandatory positional argument, added `-n/-l/-c/-y` optional filter flags. Refactored to use `spell_find_multi()` for flexible multi-filter queries. Support multi-line output for all matching spells, consolidating select functionality into palette. Clipboard copy (`--copy` or `-y` flag) copies first matched spell only. File output via shell redirection. Require minimum one filter for safety. Added 7 new integration tests covering single/multi-filter scenarios, no-match errors, and precision. All 221 core tests + 28 app tests passing. Release build successful. Eliminates need for separate T035.5 select command.

- [x] T035 Spell CLI integration test suite — 2025-12-19
        - Description: Added 10 comprehensive spell functionality tests in app/src/main.rs. Tests cover spell search (by name exact/partial, by category, multi-filter), palette generation (support/regular/area targets), data persistence, and schema compliance. All 18 app tests passing (8 export + 10 spell tests). Test data paths fixed for cross-directory execution.

- [x] T034 Spell CLI command: palette display — 2025-12-19
        - Description: Implemented `gm spell palette <name> [-c/--copy]` command with full integration. Added copy_to_clipboard() helper supporting macOS (pbcopy), Linux (xclip), and Windows (clip). Integrated palette.rs generate_spell_palette() into CLI. Sample spell data aligned with schema requirements (射程/末尾 values compliant). All tests passing; release build successful.

- [x] T033 Chat palette generation for spells — 2025-12-19
        - Description: Implemented palette.rs module with 7 functions: format_mp(), format_target(), format_duration(), format_magic_category() (kazuyasi), generate_support_palette(), generate_regular_palette(), generate_spell_palette(). 28 comprehensive tests covering MP/target/duration/category formatting, support/regular/entry-point palette generation, and integration tests. All tests passing (49/49). Support for both support spells (補助=true) and regular spells (補助=false) with correct output formats and dice roll handling.

- [x] T032.5b Chat palette specification translation & implementation plan — 2025-12-19
        - Description: Translated DESIGN_GUIDE.md spell palette specification into detailed implementation plan. Created SPELL_PALETTE_IMPLEMENTATION.md with 10 function definitions, error handling for 8+ scenarios, and implementation checklist. Created SPELL_PALETTE_TESTS.md with 28 unit/integration tests across 8 categories (MP formatting, target formatting, duration formatting, magic category, support/regular spell generation, entry point, integration). Ready for T033 palette.rs implementation.

- [x] T032.5a Chat palette specification review & revision — 2025-12-19
        - Description: Finalized spell chat palette specification in DESIGN_GUIDE.md. Translated section to English/Japanese mixed format following documentation rules. Clarified MP field structure (value/value+/special). Marked {行使修正} as literal output for dicebot replacement. Verified all spell search commands (find/list/palette) work correctly. Ready for T032.5b implementation planning.

- [x] T032 Spell CLI commands: find/list/palette (partial) — 2025-12-19
        - Description: Implemented all three spell CLI commands with working functionality. `gm spell find` supports multi-filter search (-l level, -s school). `gm spell list` shows matching spells with metadata. `gm spell palette` displays spell information. Release build successful. Ready for next phase (palette generation refinement).

- [x] T031 Spell I/O module (load multiple spell files) — 2025-12-19
       - Description: Extended io.rs with Spell-specific I/O functions. Implemented load_spells_json_array() for single/multiple file loading, save_spells_json_array_stdout() for output. All 10 tests passing. Spell data now fully loadable from JSON files.

- [x] T030 Spell query module (search by name/level/school) — 2025-12-19
       - Description: Implemented spell_find_by_name(), spell_find_by_school(), spell_find_by_level(), spell_find_multi() for combined filtering, spell_find_by_exact_name() for exact matching. All 20 query tests passing. Pattern matches Monster query module design.

- [x] T029 Sample spell data creation (JSON) & validation — 2025-12-19
       - Description: Created 9 sample spells covering MagicCat_1/2/3 categories with all kind variants (value/value+/rank for Lv, value/value+ for MP). Fixed schema compliance issues (「一瞬」unit removal, 属性 value correction). JSON schema validation: all spells pass. Sample data ready for testing.

- [x] T028a CLI Refactoring: Nested subcommand structure (gm monster/spell) — 2025-12-18
       - Description: Refactored Commands enum with MonsterCommands and SpellCommands nested enums. Implemented monster/spell top-level commands. Maintained backward compatibility with direct find/list/select/add/delete for existing users. All existing functionality verified working.

- [x] T028b Configuration: Spell path support — 2025-12-18
       - Description: Extended config.rs with SpellsConfig enum supporting single/multiple spell files. Added resolve_spells_paths() method. Updated default.toml with spell configuration examples. Added 5 new config tests (load single/multiple spells, resolve paths). All 16 config tests passing.

- [x] T028c Data Model: Spell struct implementation — 2025-12-18
       - Description: Implemented Spell struct in core/lib.rs with fields: name, school, level, effect, target, cost, notes, extra. Includes proper serde support with Japanese field name handling. Ready for JSON deserialization.

- [x] T028d JSON Schema: Magic spell schema with conditional field validation — 2025-12-18
       - Description: Created comprehensive magic.json schema. Implemented if-then-allOf pattern for `kind`-based field validation. MP (value/value+/special), Lv (value/value+/rank), and 対象 (個別/エリア) now conditionally require specific fields only. Schema tested and verified with Python validator.

- [x] T027 Documentation: Udonarium export examples in README.md — 2025-12-17
       - Description: Updated README.md and DESIGN_GUIDE.md with complete Udonarium export documentation. Added single-part and multi-part monster export examples, feature descriptions, and usage examples.
- [x] T026 Unit and integration tests: Udonarium export (22 tests) — 2025-12-17
       - Description: All XML generator tests passing (22/22). Tests cover core/non-core part generation, chat palette commands, value adjustments (-7 for hit_rate/dodge/resistance), weakness transformation, and multi-part monsters.
       - Tests verified: CorePartXmlGeneration, NonCorePartXmlGeneration, ChatPaletteGeneration (11 comprehensive tests), value adjustments, proper newline handling.
- [x] T025 CLI Integration: Udonarium export flag and help text — 2025-12-17
       - Description: Integrated Udonarium exporter into core export module. Updated CLI help text for select command with Udonarium export examples. Added ExportFormat::Udonarium enum and factory support.
- [x] T024 Udonarium exporter: Chat palette auto-generation — 2025-12-17
       - Description: Implemented auto-generation of chat palette with 5 dice roll commands (命中力, 回避力, 打撃点, 生命抵抗力, 精神抵抗力). Commands correctly reference adjusted values (-7 applied where needed). No special abilities included in chat palette per spec.
- [x] T023 Udonarium exporter: ZIP compression for multi-part monsters — 2025-12-17
       - Description: Implemented ZipFileWriter with proper multi-file packaging. Supports single-part (one XML) and multi-part (multiple XML files) monsters. File naming follows convention: monster_name.xml (single), monster_name_part_name#.xml (multi-part).
- [x] T022 Udonarium exporter: XML generation for each part — 2025-12-17
       - Description: Implemented XmlGenerator with separate core and non-core part XML templates. Proper XML structure with image section, size field, status values with -7 adjustment, chat palette, and section visibility control.
- [x] T021 Udonarium exporter: Core module design and data transformer — 2025-12-17
       - Description: Implemented data transformation pipeline: Monster → TransformedMonster/TransformedPart. Includes value adjustments (hit_rate/dodge/resistance -7), MP handling (-1→0), weakness text transformation, and part-specific data segregation.
- [x] T020 Documentation: README.md Export Features Section — 2025-12-14
      - Description: Updated README.md with comprehensive Export Features documentation. Added detailed Google Sheets setup instructions (Google Cloud Project setup, OAuth configuration via environment variables or config file, authentication flow explanation). Included supported export formats (JSON and Google Sheets), export command examples with `--export` and `--output` flags, and practical export examples with actual use cases.
- [x] T019 Phase 2.5: Google Sheets API Integration (P25-3c) — 2025-12-13
      - Description: Complete OAuth 2.0 authentication flow implementation with browser-based authorization. Full Google Sheets API v4 integration: find_empty_row() to locate empty spreadsheet rows, write_rows_to_sheet() for data writing via batchUpdate. GoogleSheetsExporter fully implemented with async/await support. Weakness field output fixed (AW column even row). Data transformer improvements for empty string handling. Total tests: 94 (80 core + 8 app + 6 new sheets tests). All passing.
      - Subtasks completed:
         1. [x] T019a: OAuth 2.0 authentication flow (browser-based with token management)
         2. [x] T019b: find_empty_row() using Google Sheets API values.get
         3. [x] T019c: write_rows_to_sheet() using Google Sheets API values.batchUpdate
         4. [x] T019d: Integration tests - full Google Sheets export workflow
         5. [x] T019e: GoogleSheetsExporter::export implementation complete
      - Dependencies added: tiny_http, webbrowser, uuid, reqwest, urlencoding
- [x] T018 Phase 2.5: Integration tests and build verification (P25-6, P25-7) — 2025-12-13
      - Description: Full test suite verification (88 tests: 80 core + 8 app). Release build success. All compilation warnings resolved. Phase 2.5 core implementation complete and ready for API integration.
- [x] T017 Phase 2.5: Export module tests (P25-5) — 2025-12-13
      - Description: Added 8 CLI integration tests in app/src/main.rs. Tests cover export format parsing, exporter factory creation, config handling, JSON export functionality, and error scenarios (empty data, invalid IDs).
- [x] T015b-g Phase 2.5: Google Sheets exporter implementation (P25-3b-g) — 2025-12-13
      - Description: Completed exporter implementation: auth.rs (OAuth credentials), sheets.rs (data transformation), sheets_api.rs (API skeleton), google_sheets.rs (error handling). 37 export tests, all passing.
- [x] T009 Data extension design guide — 2025-11-30
     - Description: Completed DESIGN_GUIDE.md with Phase 2.5 (Data Export) priority. Added extensibility patterns for multiple game systems. Migration Guide, Troubleshooting (7 scenarios), system integration examples included.
- [x] T012 Phase 2.5: Config Integration - Multiple Data Files — 2025-11-30
     - Description: Extended config.rs to support both single and multiple data files using MonstersConfig enum with #[serde(untagged)]. Updated main.rs to resolve paths from home directory. All CLI commands (find, list, select, add, delete) work with multiple files. Config accepts both formats. All 43 tests passing, release build successful.
- [x] T008d CLI Tool: I/O policy enforcement — 2025-11-30
     - Description: All commands correctly implement stdout/stderr policy. Errors to stderr (eprintln!), results to stdout (println!), exit code 1 on failure. Verified: find, list, select, add, delete commands all compliant.
- [x] T008c CLI Tool: Query/Update commands (select/add/delete) — 2025-11-30
     - Description: All three commands already implemented. `select` executes queries with -n, -l, -c filters returning JSON array. `add` supports new/overwrite confirmation dialogue. `delete` supports exact match deletion with confirmation. All functionality working as specified.
- [x] T011 Phase 2: File Flexibility (Configuration & Multiple Data Files) — 2025-11-30
    - Description: Implemented `load_multiple_json_arrays()` in `core/src/io.rs` to support multiple data files. Config file support and `--config` CLI flag were already in place. Added 3 comprehensive unit tests for multiple file loading scenarios (normal case, with empty files, with missing files). All 41 unit tests passing, release build successful.
- [x] T010 Configuration file path management — 2025-11-29
    - Description: Updated config file search to prioritize `~/.config/trpg-json/default.toml`, with fallback to `config/default.toml`. Fixed macOS path resolution using `HOME` environment variable instead of `dirs` crate. Updated help message to reflect new default path.
- [x] T008b-3c app: list command implementation — 2025-11-29
   - Description: Implemented `gm list <pattern>` with pattern matching, returns JSON for 1 hit, name list for multiple hits, error to stderr + exit 1 for 0 hits
- [x] T008b-3b app: find command implementation — 2025-11-29
   - Description: Implemented `gm find <name> [-l <Lv>] [-c <Category>]` with multi-filter support, returns JSON for 1 hit, count for multiple hits, error to stderr + exit 1 for 0 hits
- [x] T008b-3a core: query module implementation — 2025-11-24
  - Description: Implemented `find_by_name()`, `find_by_level()`, `find_by_category()` functions with unit tests and pattern matching
- [x] T008b-2 core: io module implementation — 2025-11-24
  - Description: Implemented `load_json_array()` and `save_json_array_stdout()` with `IoError` using thiserror
- [x] T008b-1 core: model definition — 2025-11-24
  - Description: Completed serde implementation of `Monster`/`Part` structs, Japanese key support, 5 unit tests passing
- [x] T008a CLI Tool: Foundation implementation — 2025-09-14
  - Description: clap integration, `gm --help`/`gm find`/`gm list` scaffolding completed
- [x] T004 Project specification Rust module design — 2025-09-14
- [x] T002 Task system organization — 2025-09-14
- [x] T005 Security operations policy implementation — 2025-09-14
- [x] T001 Initial specification review (specification agreement) — 2025-09-14
- [x] T003 Rust environment minimal setup (using Zed) — 2025-09-14
- [x] T006 JSON formatting and normalization processing — 2025-09-14
- [x] T000 task.md format migration — 2025-09-14

---

## 📋 Backlog (Phase 3.6 - Advanced Filtering System)

- [x] T040 Spell level/rank query support: Implement rank-based filtering — 2025-12-27
      - Status: COMPLETE ✅
      - Owner: Claude
      - Task: Implement rank filtering in spell query module
      
      **Implementation scope:**
      1. ✅ Add `spell_find_by_rank()` function in query.rs
      2. ✅ Update `spell_find_multi()` to support rank filtering alongside level (5 parameters)
      3. ✅ Update CLI find/palette commands: add `-r` (rank) filter flag
      4. ✅ Handle level vs rank distinction in queries
      5. ✅ Add 11 unit tests for rank queries (all passing)
      6. ✅ Add integration tests for rank filtering in palette command
      7. ✅ Update README.md with rank filtering examples
      
      **New features:**
      - ✅ `gm spell find -r 5` — find spells with rank 5
      - ✅ `gm spell palette -r 3` — show all rank 3 spells
      
      **Impact:**
      - ✅ Enables flexible spell filtering for games using rank-based systems
      - ✅ Release build successful

- [x] T040.5 Spell schoolVariant/god query support: Implement advanced filtering — 2025-12-28
      - Status: COMPLETE ✅
      - Owner: Claude
      - Task: Implement schoolVariant and god filtering in spell query module
      
      **Implementation scope:**
      1. ✅ Add `spell_find_by_school_variant()` function in query.rs
      2. ✅ Add `spell_find_by_god()` function in query.rs
      3. ✅ Update `spell_find_multi()` to 7 parameters (added schoolVariant, god)
      4. ✅ Update CLI find/palette commands: add `-v` (schoolVariant) and `-g` (god) filter flags
      5. ✅ Add 12 unit tests for schoolVariant and god queries
      6. ✅ Add 4 integration tests for schoolVariant/god filtering
      7. ✅ Update README.md with comprehensive filter examples and options table
      
      **New features:**
      - ✅ `gm spell find "name" -v "特殊"` — find spells with schoolVariant "特殊"
      - ✅ `gm spell find "name" -v "特殊" -g "神名"` — find spells with specific god
      - ✅ `gm spell palette -v "特殊"` — show all special variant spells
      - ✅ `gm spell palette -g "神名"` — show all deity-specific spells
      
      **Testing:**
      - ✅ Unit tests: 12 tests (schoolVariant/god exact match, combined filters, no match, extract helpers)
      - ✅ Integration tests: 4 tests (schoolVariant only, god only, palette integration)
      - ✅ All 275 tests passing (243 core + 32 app)
      
      **Impact:**
      - ✅ Completes spell query system with full DESIGN_GUIDE.md specification coverage
      - ✅ Enables filtering for special spell variants and deity-specific spells
      - ✅ Release build successful

## 📋 Future Phases (Post Phase 3)

### Phase 3.7: UX Improvements
- [x] T046 Error message improvements: Display applied filter conditions — 2025-12-28
      - Status: COMPLETE ✅
      - Owner: Claude
      - Priority: Medium (improves user experience during data addition work)
      - Task: Enhance error messages to show which filters were applied
      
      **Previous behavior:**
      ```
      エラー: マッチするスペルが見つかりません
      ```
      
      **Improved behavior:**
      ```
      エラー: 以下の条件でマッチするスペルが見つかりません
        - name: "ファイア"
        - level: 3
        - schoolVariant: "特殊"
        - god: "神名"
      ```
      
      **Implementation scope:**
      1. ✅ Add `format_spell_filter_conditions()` helper function
      2. ✅ Add `format_monster_filter_conditions()` helper function
      3. ✅ Update `handle_spell_find_command()` error handling
      4. ✅ Update `handle_spell_list_command()` error handling
      5. ✅ Update `handle_spell_palette_command()` error handling
      6. ✅ Update `handle_monster_find_command()` error handling
      7. ✅ Update `handle_monster_list_command()` error handling
      8. ✅ Update `handle_select_command()` error handling
      9. ✅ Add 8 unit tests for error message formatting (4 spell + 4 monster)
      10. ✅ All 283 tests passing (243 core + 40 app)
      11. ✅ Release build successful
      
      **Completed:** 2025-12-28
      
      **Benefits:**
      - ✅ Easier debugging when queries return no results
      - ✅ Better UX when working with complex filter combinations
      - ✅ Particularly helpful during spell data addition work (currently 30% complete)

- [x] T047 Statistics command: Dataset overview and distribution analysis — 2025-12-28
      - Status: COMPLETE ✅
      - Owner: Claude
      - Priority: Medium (useful for understanding dataset composition)
      - Task: Implement `stats` command for monsters and spells
      
      **Implemented features:**
      ```bash
      # Monster statistics
      gm monster stats
      # Output example (actual data: 688 monsters):
      # モンスター統計:
      #   総数: 688
      #   レベル分布:
      #     Lv 1-4:  164 (23.8%)
      #     Lv 5-8:  224 (32.6%)
      #     Lv 9-12: 141 (20.5%)
      #     Lv 13-16: 70 (10.2%)
      #     Lv 17+:   83 (12.1%)
      #   カテゴリ分布 (Top 5):
      #     蛮族: 172 (25.0%)
      #     動物:  95 (13.8%)
      #   数値フィールド範囲:
      #     命中力: 5～111
      #     回避力: 7～42
      #     打撃点: -2～38
      #     防護点: 0～34
      #     生命抵抗力: 0～46
      #     精神抵抗力: 0～47
      
      # Spell statistics
      gm spell stats
      # Output example (actual data: 226 spells):
      # スペル統計:
      #   総数: 226
      #   レベル分布:
      #     Lv 1-5:  101 (44.7%)
      #     Lv 6-10:  64 (28.3%)
      #     Lv 11-15: 51 (22.6%)
      #     Lv 16+:    0 (0.0%)
      #   系統分布 (Top 5):
      #     戊系:  60 (26.5%)
      #     丁系:  54 (23.9%)
      #     己系:  46 (20.4%)
      #   種別:
      #     レベル型: 216 (95.6%)
      #     ランク型:  10 (4.4%)
      ```
      
      **Implementation scope:**
      1. ✅ Add `stats.rs` module in core for statistics calculation
      2. ✅ Implement `MonsterStats` and `SpellStats` structs
      3. ✅ Add `gm monster stats` CLI command
      4. ✅ Add `gm spell stats` CLI command
      5. ✅ Add distribution calculation functions (level, category, school)
      6. ✅ Add numeric field range calculation (monster hit_rate, dodge, damage, armor, resistances)
      7. ✅ Add formatted output functions
      8. ✅ Add 8 unit tests for statistics calculation
      9. ✅ All 291 tests passing (251 core + 40 app)
      10. ✅ Release build successful
      
      **Completed:** 2025-12-28
      
      **Benefits:**
      - ✅ Quick overview of dataset composition
      - ✅ Identify gaps in data coverage (e.g., no Lv 16+ spells)
      - ✅ Useful for balancing data across levels/categories
      - ✅ Helps plan future data addition work

### Phase 4: 高度な機能
- [ ] T041 Phase 4: スキルシステムの実装（流派特技）
   - スキルと流派は構成が違うため、2つのタスクに分ける（2026-12-19 Operator）。優先順位は T064 の後
   - [ ] T041a スキル
   - [ ] T041b 流派
- [ ] T042 Phase 4: ランク制の魔法システムの実装（ランク制魔法）
- [x] T043 Phase 4: Chat palette export to clipboard — 2026-10-31
      - Status: COMPLETE ✅ (covered by T048: CCFolia export copies the chat palette to the clipboard via `commands`; spell palette clipboard copy already available via `gm spell palette --copy`)
- [x] T048 Phase 4: CCFolia (ココフォリア) clipboard export for monsters — 2026-10-31
      - Status: COMPLETE ✅
      - Owner: Claude
      - Version: 0.8.0
      - Task: Copy a monster to the clipboard as a CCFolia character piece

      **Usage:**
      ```bash
      gm monster select -n "モンスター名" --export ccfolia             # copy first core part
      gm monster select -n "モンスター名" --export ccfolia --part 2    # copy 2nd part
      gm monster select -n "モンスター名" --export ccfolia --output piece.json
      ```

      **Implementation scope:**
      1. ✅ Add `export/ccfolia.rs` in core (`{"kind":"character","data":{...}}` per part)
      2. ✅ Field mapping: status = HP/MP/防護点, params = 命中力/回避力/生命抵抗力/精神抵抗力 (-7) + 打撃点 + ダメージ軽減, memo = 知名度/弱点値/先制値/弱点/移動速度/特殊能力
      3. ✅ Reuse Udonarium `PartNamer` / `DataTransformer` and the same chat palette
      4. ✅ CLI: `--export ccfolia` (clipboard by default, `--output` writes file), `--part <n>` (1-based)
      5. ✅ Single monster only (CCFolia accepts one character per paste); multi-part defaults to first core part
      6. ✅ Format verified against official spec: https://docs.ccfolia.com/developer-api/clipboard-api (beta v1.19.0)
      7. ✅ 6 unit tests added; all 260 tests passing (258 core + 2 app)
      8. ✅ Release build successful; manually verified paste into a CCFolia room
- [x] T049 Phase 4: TUI mode (`gm tui`) — design drafted 2026-10-31、完了 2026-11-01
      - Status: ✅ 完了（T049a〜T049g すべて実装済み。後続は T050 / T051）
      - Owner: Claude
      - Design doc: TUI_DESIGN.md
      - Goal: search → inspect → copy/export with keyboard only (ratatui + crossterm)
      - Planned subtasks: T049a refactor (Result-returning export helpers) / T049b skeleton / T049c monster tab / T049d CCFolia copy / T049e spell tab / T049f modals & docs / T049g level & category filters
      - Follow-up: T050 export modal, stats view, add/delete in TUI
      - [x] T049a 前準備リファクタ（0.8.1）— 2026-10-31
        1. ✅ `commands::monster::ccfolia_json(monster, part) -> Result<CcfoliaPiece, CcfoliaError>` を切り出し
        2. ✅ `commands::monster::export_monsters(monsters, format, output) -> Result<(), ExportError>` を切り出し
        3. ✅ CLI ハンドラは上記を呼んで表示・終了するだけに変更（出力文言・終了コードは不変）
        4. ✅ app に `thiserror` を追加。エラーの `Display` は CLI 文言と同一
        5. ✅ 単体テスト 7 件追加。全 267 件通過（core 258 + app 9）
      - [x] T049b TUI 骨格（0.9.0）— 2026-10-31
        1. ✅ `gm tui [monster|spell]` サブコマンドを追加（既存 CLI サブコマンドは無変更）
        2. ✅ 依存に `ratatui 0.30.2` を追加（crossterm は `ratatui::crossterm` 経由）
        3. ✅ `app/src/tui/`: `mod.rs`（起動・イベントループ）/ `app.rs`（状態）/ `action.rs`（キー→Action）/ `update.rs`（純粋な状態遷移）/ `ui/mod.rs`（描画）
        4. ✅ `ratatui::init`/`restore` で raw mode・alternate screen・panic hook を処理。stdin/stdout が TTY でなければ起動せずエラー終了
        5. ✅ データは端末切替前に読み込む（モンスター失敗は stderr に出して終了、スペル失敗はステータス行に表示しスペルタブを「データなし」）
        6. ✅ 空の2タブ画面（ヘッダー: タブ＋件数、本文、ステータス行、キーヘルプ行）。`1`/`2` でタブ切替、`q`/`Ctrl-c` で終了。高さ 15 行未満は警告表示
        7. ✅ 単体テスト 10 件追加（Action 変換・update・TestBackend 描画 80/120 桁）。全 277 件通過（core 258 + app 19）
        8. ✅ 疑似端末で起動 → タブ切替 → 終了、alternate screen からの復帰を確認
      - [x] T049c モンスタータブ（0.10.0）— 2026-10-31
        1. ✅ 検索バー: 名前の部分一致（`core::query::find_multi` を使用）で入力のたびに即時再検索。`/` でフォーカス、`Enter`/`Esc` でリストへ、`Backspace`・`Ctrl-u`（クリア）。フォーカス中は端末カーソルを入力位置に置く
        2. ✅ 結果リスト: Lv 昇順 → 名前順。カテゴリ列は「アンデッド」（全角5文字）が収まる 10 桁、残りを名前列に割り当て。`↑↓`/`jk`・`PgUp`/`PgDn`・`g`/`G`。ヒット 0 件は `format_monster_filter_conditions` の条件一覧を表示。再検索後も選択中の項目がヒットしていれば選択を保持
        3. ✅ 詳細ペイン: 見出し・知名度/弱点値・先制値・抵抗・移動（-1 は `-`）・弱点、部位表（MP -1 は `--`、コアは `*`）、選択部位の部位特殊能力・共通特殊能力・備考（空の節は省略、折り返し＋`PgUp`/`PgDn`/`g`/`G` でスクロール）
        4. ✅ 部位選択: 詳細ペインで `↑↓`/`jk`。既定はココフォリア出力と同じ最初のコア部位。`selected_part` は `part[]` の index で、T049d では `+1` して `ccfolia_json` に渡せばよい
        5. ✅ `Tab`/`Shift-Tab` でペイン移動（検索 → リスト → 詳細）、フォーカス中のペインは枠を強調。キーヘルプ行はフォーカスごとに切り替え。ヘッダーに「総件数中 ヒット件数」
        6. ✅ 新規: `tui/format.rs`（表示用整形の純粋関数）、`tui/ui/{search,list,detail}.rs`。曖昧幅の記号を避け、節見出しは `【】`、選択記号は `>`
        7. ✅ 単体テスト 22 件追加（整形・Action 変換・update・TestBackend 描画 80/120 桁）。全 299 件通過（core 258 + app 41）
        8. ✅ 疑似端末で起動 → 検索 → 詳細ペイン移動 → 終了を確認
      - [x] T049d ココフォリアコピー（0.11.0）— 2026-10-31
        1. ✅ `c`（結果リスト・詳細ペイン）で選択中モンスターの選択部位をココフォリア形式でクリップボードへコピー。`selected_part + 1` を `ccfolia_json` に渡す。検索バーでは文字入力、スペルタブでは無効
        2. ✅ `update` を `Option<Effect>` 返却に変更し、新規 `tui/effect.rs`（`Effect::CopyToClipboard`）でクリップボード書き込みを実行。`update` は純粋なまま
        3. ✅ ステータス行: 成功 `"…" をココフォリア形式でクリップボードにコピーしました`、未選択は情報、`CcfoliaError`・クリップボード失敗はエラー（CLI と同じ文言）
        4. ✅ キーヘルプ行に `c:ココフォリア` を追加（80 桁に収まるよう短縮）
        5. ✅ 単体テスト 10 件追加（Action 変換・update のコピー要求・Effect 実行の成功/失敗・描画）。全 309 件通過（core 258 + app 51）
        6. ✅ 疑似端末で起動 → 詳細ペインで `c` → ステータス行の成功表示とクリップボードの JSON を確認
      - [x] T049e スペルタブ（0.12.0）— 2026-10-31
        1. ✅ スペルタブにモンスタータブと同じ検索バー・結果リスト・詳細ペインを実装（名前の部分一致は `core::query::spell_find_multi` を使用）。検索語・選択・詳細スクロールはタブごとに保持（`ListView` に `detail_scroll` を移動）
        2. ✅ 結果リスト: Lv 列は `9` / `5+` / `R2`、並びはレベル系昇順 → ランク昇順 → 名前順、右端は系統。ヒット 0 件は `format_spell_filter_conditions` の条件一覧、データなしは「スペルデータがありません」。ヘッダーは「総件数中 ヒット件数」
        3. ✅ 詳細ペイン: 見出し（Lv/ランク・系統・schoolVariant・god）、MP・時間／対象／射程(`術者(30m)` 併記)・形状／抵抗・属性、【効果】。チャットパレットはプレビューしない。`↑↓`/`jk`/`PgUp`/`PgDn`/`g`/`G` でスクロール
        4. ✅ `y`: 選択中スペルのパレットをコピー（ステータス行に先頭部分を表示）。`Y`: ヒット全件を改行区切りでコピー（生成失敗は除外して件数・名前を表示、全件失敗はエラー）。モンスタータブでは無効、`c` はスペルタブで無効
        5. ✅ core: 表示に再利用するため `export::palette::{format_mp, format_target, format_duration}` を `pub` に
        6. ✅ 新規: `tui/format.rs` に `SpellLevel` / `spell_title` / `spell_summary` / `spell_range` / `spell_sections`。キーヘルプ行（スペル用）を追加し 80 桁に収まることをテスト
        7. ✅ 単体テスト 20 件追加（整形・Action 変換・update のコピー要求/失敗/タブ別無効・描画 80/120 桁）。全 329 件通過（core 258 + app 71）
        8. ✅ 疑似端末（サンプル設定）で起動 → 検索 → `y` / `Y` → ステータス行の成功表示とクリップボードのパレットを確認
      - [x] T049f モーダル・狭い端末対応・README（0.13.0）— 2026-10-31
        1. ✅ ヘルプモーダル（`?`）: 全キーバインドと検索構文（段階1）を節ごとに表示。内容は新規 `tui/help.rs` の定数で持ち、キー列の桁をそろえる
        2. ✅ JSON ビューモーダル（`J`）: 選択中のモンスター／スペルを `serde_json::to_string_pretty` で整形して表示。`y` で JSON 全文をコピー。未選択は情報表示
        3. ✅ モーダル共通: 本文領域に重ねて表示（ステータス行・キーヘルプ行は隠さない）。`↑↓`/`jk`/`PgUp`/`PgDn`/`Space`/`g`/`G` でスクロール、`Esc`/`q`/`Enter`/開いたキーで閉じる、`Ctrl-c` で終了。表示中は他のキーを受け付けない。新規 `tui/ui/modal.rs`、`App.modal: Option<Modal>`
        4. ✅ 狭い端末（幅 100 桁未満）: 結果リスト ⇔ 詳細の1ペイン表示。`Enter`（結果リスト → 詳細）/ `Esc`（詳細 → リスト）で切り替え（`Action::FocusDetail` を追加）
        5. ✅ キーヘルプ行に `Enter:詳細` `J:JSON` `?:ヘルプ` を追加し、80 桁に収まるよう `PgUp/Dn`・`Tab`・`1/2` はヘルプへ移動。モーダル用のキーヘルプ行を追加
        6. ✅ 見出し（`【】`）と折り返し行数の見積もりを `ui/mod.rs` に共通化（詳細ペインとモーダルで共用）
        7. ✅ README に「TUI モード（`gm tui`）」の節を追加（日本語）。TUI_DESIGN.md §4.3 / §4.6 / §6 / §7.1 を更新
        8. ✅ 単体テスト 15 件追加（Action 変換・update のモーダル開閉/スクロール/コピー/操作の遮断・描画 60/80/99/100/120 桁）。全 344 件通過（core 258 + app 86）
        9. ✅ 疑似端末（サンプル設定、120×30 と 80×24）で `?` → `G` → `q` → `J` → `y` → `Esc` → `Enter` → `2` → `J` → `q` → `q` を確認（ステータス行の成功表示とクリップボードの JSON を確認）
      - [x] T049g 検索構文 段階2・`←→` タブ切替（0.14.0）— 2026-11-01
        1. ✅ 新規 `tui/query.rs`: `parse_monster_query` / `parse_spell_query`（純粋関数）と `MonsterQuery` / `SpellQuery`。モンスターは `lv:` `cat:`/`c:`、スペルは `lv:` `school:`/`s:`。判定は core の `find_multi` / `spell_find_multi`（CLI と同じ）
        2. ✅ フリーワードは名前の部分一致（複数は AND）。キーは英字のみ・大文字小文字無視・全角 `：` も可。英字以外の接頭辞（`テスト:改` など）はフリーワード
        3. ✅ 解釈できない条件（空の値・整数でない `lv:`・重複・タブで使えないキー）は検索バーを黄色にして `[理由]` を表示し、直前の結果を残す（`ListView.query_error`）
        4. ✅ ヒット 0 件の条件一覧に level / category / school を表示。未入力時の案内をタブ別の入力例に変更
        5. ✅ 設計書 §6 のうち未実装だった `←`/`→` のタブ切り替えを追加（結果リスト・詳細ペイン。検索バー・モーダルでは無効）
        6. ✅ ヘルプモーダルの「検索構文」節を段階2の内容に更新。README に「検索構文」の節を追加。TUI_DESIGN.md §4.3 / §5 / §6 を更新
        7. ✅ 単体テスト 15 件追加（パーサ 9・update 3・描画 3。Action 変換のテストに `←→` を追記）。全 359 件通過（core 258 + app 101）
        8. ✅ 疑似端末（サンプル設定、100×24）で `lv:abc` の警告 → `c:アンデッド` → `テ lv:6`（0 件の条件一覧）→ `→` でスペルタブ → `s:x` → `?` を確認
- [x] T050 Phase 4: TUI エクスポートモーダル・stats 画面 — 2026-11-01 着手、完了 2026-11-01
      - Status: ✅ 完了（T050a〜T050c すべて実装済み。後続は T051）
      - Owner: Claude
      - Design doc: TUI_DESIGN.md §4.3 / §6 / §11
      - 範囲の決定（2026-11-01、Operator と合意）: 追加・削除は TUI に入れない。追加は JSON を作って CLI の `gm monster add`、削除も破壊的操作なので CLI の `gm monster delete` で行う（TUI_DESIGN.md Q7）
      - Planned subtasks: T050a エクスポートモーダル（JSON / Udonarium）/ T050b Sheets エクスポート（TUI 一時停止 → OAuth → 復帰）/ T050c stats 画面
      - [x] T050a エクスポートモーダル（0.15.0）— 2026-11-01
        1. ✅ モンスタータブの結果リスト・詳細ペインで `e`: ヒット中の全件（結果リストの並び順）を書き出すモーダル。ヒット 0 件・スペルタブは情報表示で開かない
        2. ✅ 形式は JSON / Udonarium (ZIP)。`Tab`/`Shift-Tab`/`↑↓` で切り替え、出力先が前の形式の拡張子で終わっていれば付け替え
        3. ✅ 出力先は文字入力（`Backspace`・`Ctrl-u`）。入力フォーム専用のキー解釈 `action::from_form_key`（`q` なども文字として入る）。`Enter` で実行、`Esc` でキャンセル、空なら「出力先のパスを入力してください」
        4. ✅ `Effect::Export` → `commands::monster::export_monsters`（CLI と共通）。先頭の `~` / `~/` はホームへ展開。成功・失敗の文言は CLI と同じ。前回の形式と出力先を `App.last_export` に保持
        5. ✅ Udonarium エクスポーターが stderr に書く進捗で画面が崩れないよう、実行後に全面を描き直す（`clear_region(All)` + `swap_buffers`。`Terminal::clear` はカーソル位置の問い合わせに応答しない端末でエラーになるため使わない）
        6. ✅ キーヘルプ行に `e:出力`（80 桁に収めるため詳細ペインの `PgUp/Dn:本文` はヘルプへ移動）。ヘルプモーダルに「エクスポート」節。README に「エクスポート（`e`）」の節、TUI_DESIGN.md §4.3 / §6 / §11 / §13 を更新
        7. ✅ 単体テスト 16 件追加（Action 変換 2・update 8・Effect 実行 5・描画 1）。全 375 件通過（core 258 + app 117）
        8. ✅ 疑似端末（サンプル設定、100×24）で `e` → パス入力 → `Enter`（JSON 20 件）→ `e`（前回のパスを引き継ぎ）→ `Tab`（`.zip` に付け替え）→ `Enter`（ZIP に XML 22 件）を確認
      - [x] T050c 統計モーダル（0.16.0）— 2026-11-01
        1. ✅ 結果リスト・詳細ペインで `S`: 現在のタブの統計を core の `MonsterStats` / `SpellStats` で集計して表示（CLI の `stats` と同じ内容。core の見出し行は除く）
        2. ✅ 検索で絞り込み中は `【ヒット中 N 件（検索: …）】` → `【全件 M 件】` の順。検索構文エラーで直前の結果を残しているときは検索語を出さない。データ 0 件は情報表示
        3. ✅ スクロールは JSON ビューと共通。`Esc`/`q`/`Enter`/`S` で閉じる。`ModalKind::Stats` を追加
        4. ✅ ヘルプモーダル・キーヘルプ行（モーダル用）・README・TUI_DESIGN.md §4.3 / §6 を更新
        5. ✅ 単体テスト 7 件追加（Action 変換 1・update 5・描画 1）。全 382 件通過（core 258 + app 124）
        6. ✅ 疑似端末（サンプル設定、100×30）で `/` → `ゴ` → `Enter` → `S` → `G` → `q` を確認
      - [x] T050b Sheets エクスポート（0.17.0）— 2026-11-01
        1. ✅ エクスポートモーダルの形式に Google Sheets を追加（JSON → Udonarium → Sheets の順）。入力欄は「シートID」で、ファイルの出力先とは別に保持（`ExportForm.path` / `sheet_id`、`input()` / `input_mut()`）
        2. ✅ ID が空なら「スプレッドシート ID を入力してください」。`~` の展開はファイル形式のみ。`App.last_export` を `ExportForm` に変更し ID も引き継ぐ
        3. ✅ 実行は TUI を一時停止（`tui::run_suspended`: alternate screen を抜けて raw mode 解除 → `export_monsters` → 結果を表示 → `Enter` 待ち → 復帰・全面再描画）。OAuth の案内・進捗は通常の画面で読める。結果はステータス行にも表示（`Effect::needs_suspend`）
        4. ✅ `StatusKind::prefix()` を追加し、ステータス行と一時停止中の結果表示で共用
        5. ✅ README のエクスポート節、TUI_DESIGN.md §2 / §4.3 / §7.4 / §12 を更新
        6. ✅ 単体テスト 3 件追加（update 1・Effect 2）、既存テスト 2 件を Sheets 込みに更新。全 385 件通過（core 258 + app 127）
        7. ✅ 疑似端末（サンプル設定、100×24）で `e` → `Tab` `Tab` → 短い ID → `Enter` → 一時停止画面にエラーと案内 → `Enter` で TUI に戻りステータス行にエラーを確認
        8. ✅ Sheets への実際の書き込みは Operator が確認（2026-11-09、T051 の `E` から）
- [x] T052 CLI `monster add` / `delete` の保存先修正（fix, 0.17.1）— 2026-11-01 登録、完了 2026-11-01
      - Status: ✅ 完了（Known Issues の該当項目を解消）
      - 背景: Known Issues「`gm monster add` / `delete` が全ファイルの内容を最初のファイルへ保存する」
      - 実装:
        1. ✅ データファイルを1つずつ `io::load_json_array` で読み込み、対象のモンスターを含むファイルだけを書き戻す。`load_multiple_json_arrays` の結果は保存に使わない
        2. ✅ 削除: 同名が複数ファイルにあるときは、確認メッセージにファイルを列挙し、承認されたらすべてから削除（従来の「その名前をすべて消す」挙動を維持）
        3. ✅ 追加: 新規は最初のファイルの末尾へ（従来どおり）。同名の上書きは、該当ファイルそれぞれで同じ位置に置き換える（同じファイル内の重複は1件にまとめる）
        4. ✅ 処理本体を `add_monster_to_files` / `delete_monster_from_files`（確認はクロージャで受け取る）と `MonsterFileError` に分離し、CLI ハンドラは表示と終了だけを行う。読み込みエラーにはファイルのパスを含める。データファイル未設定でも panic しない
        5. ✅ 成功メッセージに書き換えたファイルを表示。README に保存先の説明、TUI_DESIGN.md §Q7 の既知の注意を更新
        6. ✅ 単体テスト 11 件追加（2ファイル構成: add 新規・add 上書き・add キャンセル・複数ファイルの上書き・delete 2 件・複数ファイルの削除・未発見とキャンセル・データファイルなし・置き換え関数）。全 395 件通過（core 258 + app 137）
        7. ✅ 実機（サンプルデータを 3 件ずつ 2 ファイルに分けた設定）で delete（2つ目のファイル）・add 上書き（2つ目）・add 新規（1つ目）・delete キャンセル・未発見を確認。他のファイルは変化なし
      - 見送り: `add` の保存先を選ぶオプション（`--file` など）は今回は追加しない（必要になったら別タスク）
- [x] T053 TUI 1行入力のカーソル移動（検索バー・エクスポートの入力欄）（feat, 0.18.0）— 2026-11-01 登録、完了 2026-11-01
      - Status: ✅ 完了
      - 背景: 今の入力欄は末尾への追加・削除しかできず、長いパスや検索語の途中を直せない。エクスポートモーダルの形式切り替えは `↑↓` / `Tab` のままにし、`←→` はカーソル移動に使う（2026-11-01 合意）
      - 未決事項の扱い: 範囲は検索バーとエクスポートの入力欄の両方（方針案1の共用部品に合わせた）。新しいキー操作の追加なので feat で 0.18.0 とした（Operator の確認待ち）
      - 実装:
        1. ✅ 1行入力の部品 `tui/input.rs` の `LineInput`（入力文字列＋文字単位のカーソル位置＋表示のずらし量）。`ListView.query` と `ExportForm.path` / `sheet_id` をこれに置き換え
        2. ✅ キー: `←` / `→` で1文字移動（全角も1文字）、`Home` / `End`（`Ctrl-a` / `Ctrl-e`）で先頭・末尾、`Backspace` はカーソルの前、`Delete` はカーソル位置を削除、文字はカーソル位置に挿入。解釈は `action::from_line_input_key` で検索バーとフォームが共用。Action に `DeleteCharForward` / `CursorLeft` / `CursorRight` / `CursorHome` / `CursorEnd` を追加
        3. ✅ 検索バーは入力が変わったときだけ再検索（カーソル移動では検索し直さない）。検索バー以外の `←→`（タブ切り替え）・`Home`/`End`（先頭・末尾）は従来どおり
        4. ✅ 枠に収まらない入力は、カーソルが見える位置まで横にずらして表示（ずらし量は描画時に書き戻し、なるべく動かさない）。省いた側に `<` / `>`。検索バーにも適用（従来は右端で切れていた）
        5. ✅ 端末カーソル（IME の変換窓の位置）を入力のカーソル位置に合わせる
        6. ✅ キーヘルプ行に `←→:カーソル`（80 桁に収めるため検索中の `↑↓:選択`、エクスポート中の `文字入力:出力先` は省略。ヘルプモーダルには記載）。ヘルプモーダル・README（「入力欄の編集」節）・TUI_DESIGN.md §4.3 / §6 を更新
        7. ✅ 単体テスト 11 件追加（LineInput 7・Action 変換 1・update 2・描画 1）、既存テスト 2 件を更新。全 406 件通過（core 258 + app 148）
        8. ✅ 疑似端末（サンプル設定、100×24）で `/` → `ゴリン`（0 件）→ `←←` → `ブ`（「ゴブリン」に絞り込み）→ `Enter` → `e` → `←`×5 → `_2` → `Home` → `x` → `Delete` → `Enter` で `xonsters_2.json`（ゴブリン 1 件）が書き出されることを確認
      - Operator 確認（実端末、2026-11-01）:
        1. ✅ 検索バーで日本語入力中、IME の変換窓が入力のカーソル位置に出る（`←` で途中に戻してから入力した場合も）
        2. ✅ 検索バーで `←` `→` `Home` `End` `Ctrl-a` `Ctrl-e` `Delete` が効き、検索バー以外では `←→` がタブ切り替えのまま
        3. ✅ 枠より長い入力が枠からはみ出さず、入力した分だけ末尾側から表示される。途中・先頭へ戻したときも隠れた側に `<` / `>` が出る
        4. ✅ エクスポートモーダルで `←→` はカーソル移動、`Tab` / `↑↓` は形式切り替え
- [x] T054 TUI データ再読み込みキー（feat, 0.19.0）— 2026-11-01 登録、完了 2026-11-01
      - Status: ✅ 完了
      - 背景: TUI はデータを起動時に一度だけ読む。CLI の `add` / `delete` やエディタでデータを直したあと、反映するには TUI の再起動が必要
      - 決定: キーは方針案どおり `R`（2026-11-01、Operator が実装を許可）
      - 実装:
        1. ✅ 結果リスト・詳細ペインで `R`（`Action::Reload`）。検索バーでは文字入力、モーダル・エクスポートフォームでは無効
        2. ✅ 起動時のデータファイルを `App.sources`（`DataSources`）に保持。`update` は `Effect::Reload` を返し、`effect::execute` が `effect::load_data` で読み直して `App::apply_reload` を適用（`execute` は `&mut App` を受け取るように変更）
        3. ✅ 検索語・タブ・フォーカスはそのまま両タブの結果を作り直す。選択中の項目は名前で探し（同名は最初のもの）、見つからなければ同じ行（末尾を超えれば末尾）。同じ項目なら部位の選択（範囲外なら既定）と本文のスクロールも保つ
        4. ✅ 検索語が解釈できない状態なら直前に解釈できた条件で作り直し、警告は残す
        5. ✅ 読み込みに失敗した種類（モンスター / スペル）は前のデータのまま、ステータス行に `… を読み込めません（前のデータのままです）: …`。成功した種類は反映。全部成功なら `データを再読み込みしました（モンスター N 件・スペル M 件）`
        6. ✅ スペルの読み込み（未設定なら空）を `effect::load_spells` にまとめ、起動時と共用。ヒット結果の計算を `monster_hits` / `spell_hits` に分離
        7. ✅ ヘルプモーダルの「全体」節・README のキー表・TUI_DESIGN.md §4.3 / §6 / §9 を更新（キーヘルプ行は 80 桁に収めるため追加しない。`S` と同じ扱い）
        8. ✅ 単体テスト 10 件追加（Action 変換 1・update/apply_reload 7・Effect 実行 2）。全 416 件通過（core 258 + app 158）
      - Operator 確認（実端末、2026-11-01）: 1〜5 すべて OK
        1. ✅ `gm tui` を起動したまま、別の端末で `gm monster add <JSON>` を実行 → TUI で `R` → 追加したモンスターが結果リストに出て、ステータス行に「成功: データを再読み込みしました（モンスター N 件・スペル M 件）」
        2. ✅ 検索語を入れてリストの途中の項目を選び、詳細ペインで部位を変えた状態で、別の項目を `gm monster delete` → `R` → 検索語・タブ・選択中の項目・部位の選択がそのまま
        3. ✅ 選択中の項目そのものを削除して `R` → 同じ行の項目（末尾なら末尾）が選ばれる
        4. ✅ データファイルをエディタで壊して（JSON の構文エラーなど）`R` → ステータス行にエラー、画面のデータは前のまま。直して `R` で復帰
        5. ✅ 検索バーで `R` を押すと文字として入力される／ヘルプ（`?`）表示中の `R` は何も起きない
- [x] T051 TUI 選択リストペイン（feat, 0.20.0）— 2026-11-09 完了
      - Status: ✅ 完了
      - Design doc: TUI_DESIGN.md §4.5
      - 実装:
        1. ✅ 結果リストの `Space` で追加・解除。`ListView.picks`（元データの index、追加順）にタブごとに保持し、検索を変えても残す。選択済みの行は名前の前に `✓`
        2. ✅ ペイン（新規 `tui/ui/picks.rs`）: 空なら出さない。幅 120 桁以上は3ペイン、それ未満は `v` でフォーカスしたときだけ詳細の位置（100 桁未満は全幅）に表示
        3. ✅ `Focus::Picks`: `v` / `Esc`、項目があるときだけ `Tab` の巡回に入る。`↑↓`/`jk`/`PgUp`/`PgDn`/`g`/`G` で移動、`x` で外す。空になったら結果リストへ戻す
        4. ✅ `C`: スペルの選択全件のパレットを追加順にコピー（`Y` と処理を共用）。モンスタータブでは無効
        5. ✅ `E`: モンスターの選択全件を追加順にエクスポート（`ExportForm.target`）。`e` はヒット全件のまま
        6. ✅ `R` のあとは名前で引き直し、データから消えた項目は外して件数をステータス行に表示
        7. ✅ ヘルプモーダル・キーヘルプ行（結果リストの `↑↓/jk:選択` を `Space:選択` に）・README・TUI_DESIGN.md §4.3 / §4.5 / §6 / §11 / §13 を更新
        8. ✅ 単体テスト 16 件追加。全 432 件通過（core 258 + app 174）
      - 設計書からの変更: `J`/`K` の並べ替えは入れない（`J` は JSON ビューと衝突）。`Y` は残す。`✓` は行末ではなく名前の前
      - Operator 確認（実端末、2026-11-09）: すべて OK
        1. ✅ `Space` で `✓` が付き、検索し直しても消えない。名前が溢れるモンスターでも正しく付き、末尾を崩さない
        2. ✅ 幅 120 桁以上の3ペインが読め、空に戻すと2ペイン。長い名前もペインからはみ出さない
        3. ✅ `v` / `Esc` の移動、幅 120 / 100 桁未満の表示、`x`、空のときの案内、ペイン内のスクロール
        4. ✅ `C` の順序、`E` の JSON / Udonarium / Sheets 出力、`E` のあとの `e` がヒット全件に戻ること、空のときの案内
- [ ] T044 Phase 4: 複数システムへの対応（SW2.5 以外への拡張）
- [ ] T045 Phase 4: スキル / ランク制魔法の CLI コマンド（gm skill find/list/palette）
   - 方針（2026-11-09 Operator 確認）: 特技は `format_magic_category` を通さず、判定の式も別に定める。2文字の特技に「魔法」が付くのを避けるため、スペルの「2文字なら魔法」のルールは変えない
- [ ] T064 Phase 4: 拡張素材を持つレベル制の魔法
   - スキーマは決定済み: `DESIGN_GUIDE.md` の「拡張のフィールド（`拡張`）」（2026-12-19 Operator）。どの系統のスペルにも置け、検索とチャットパレットの対象外
   - 最初の一歩（2026-12-20）: `data/sample/spells_sample.json` に拡張を2要素持つスペル `Magic_70001`（素材 `Material_A` / `Material_B`）を追加。テストを3件追加: 読み書きしても拡張が残る（`io.rs` の `test_spell_extension_survives_save_and_load`）、チャットパレットに拡張が出ない（`palette.rs` の `test_palette_excludes_extension`）、拡張の素材名・効果の文字で検索しても一致しない（`query.rs` の `test_extension_text_is_not_searched`）。コードの変更なしで通る
- [x] T055 ドキュメントの日本語化 — 2026-11-09
   - 背景: Operator が日本語の方が読みやすいため、英語が残る文書を日本語化する。CLI ヘルプと `TUI_DESIGN.md` はすでに日本語なので対象外
   - 方針（2026-11-09 確定）: 現役の文書を優先する。`DESIGN_GUIDE.md` は忠実な翻訳のみとし、古い記述の整理は別タスクにする。見出しも日本語にする（固有名詞は原文のまま）
   - 翻訳の共通ルール
      - コード識別子、JSON キー、コマンド、ファイルパスは原文のまま。コードブロックは説明コメントだけ翻訳する
      - 用語は `README.md` の TUI の節と `TUI_DESIGN.md` に合わせる（スペル、部位、エクスポート）。`Phase N` はタスク名として原文のまま
      - 翻訳コミットでは内容を変えない。古い記述や、汎用名に置き換えるべき固有名（例: `DESIGN_GUIDE.md:1013` の見出し）に気づいたら T055e の一覧に回す
      - 過去のタスク記録にある行番号参照は履歴なので直さない
   - コミット: 差分は追加と削除の合計で200行以内（原文で約100行ずつ、節の切れ目で分ける）。1コミットごとに Operator が確認する。`文書` 型なのでバージョンは上げない
   - [x] T055a `README.md`（2コミット）— 2026-11-09
   - [x] T055b `AGENTS.md`（AI Behavior and Ethics Policy の節を除く、1コミット）— 2026-11-09
   - [x] T055c `DESIGN_GUIDE.md`（8コミット）— 2026-11-09
      - Udonarium の節を訳すコミットで、`rust/core/src/export/udonarium/data_transformer.rs:131` のコメントの見出し名も更新する
   - [x] T055d `tasks.md` の未完了の節と決定事項（Meta、Priority Now、In Progress、未完了タスク、Canceled、Known Issues、Decisions & Links）— 2026-11-09
   - [x] T055e 翻訳中に見つけた古い記述の整理 — 2026-11-09
      - 文書の例: トレントなどの数値と部位構成の例を架空のデータに置き換えた（2026-11-09）。ゴブリン、ファイア・ボール、上級剣術は一般的な語なので残す（Operator 判断）
      - `data/sample/monsters_sample.json`、`TUI_DESIGN.md:201`、テストのトレントなどはそのまま残す（Operator 判断）
      - 「エンティティ」は「項目」などに置き換えた
   - T055f `tasks.md` の完了済み履歴の翻訳: 見送り（2026-11-09 Operator 判断。完了済みの履歴は英語のまま残す）
- [x] T056 ドキュメントとソースコードの整合確認 — 2026-11-09
   - 背景: T055 では翻訳中に気づいた食い違いだけを直し、文書とコードの系統的な照合はしていない
   - 方針: コードを正とする。まず読み取りだけで照合して食い違いの一覧を作り、Operator が文書を直すものとコードの方がおかしいものを判断してから修正する。コードの不具合は別タスクに分ける
   - 対象外: `TUI_DESIGN.md`（更新が続いていてずれが少ないはず）、シナリオと Phase 3 の設計例（将来の構想）、`tasks.md` の完了済み履歴（過去の記録）
   - [x] T056a `README.md` 全体（コマンドとオプションに加え、TUI、検索構文、エクスポートの節も対象）— 2026-11-09
   - [x] T056b `DESIGN_GUIDE.md` の仕様の節（Udonarium、スペルのチャットパレット、Google Sheets、`Lv` などのデータ構造）— 2026-11-09
   - [x] T056c `DESIGN_GUIDE.md` の構成図、参考資料、トラブルシューティング。割り当てのない節（ロードマップの Phase 1〜2.5、コード構成、セキュリティ、テスト戦略、移行ガイド、状況と次の手順）も含める — 2026-11-09
- [ ] T057 Google 認証まわりの改善（T056a で発見）
   - 背景: `README.md` は現在の動作に合わせて直したが、次の点はコード側を改善する余地がある
   - [x] T057a `credentials.json` の権限を制限する（`rust/core/src/export/auth.rs` の `save_credentials` は `fs::write` のみ）— 2026-12-19
      - 対応: `fs::write` を `OpenOptions` に置き換えた。Unix では `mode(0o600)` で作成し、既存のファイルは中身を書く前にファイルハンドルで `set_permissions(0o600)` する（どちらも `#[cfg(unix)]`）。新しい中身が 600 より広い権限のファイルに書かれる時間はない。Windows は従来どおり。新規作成と既存 644 の上書きの Unix 限定テストを追加。`x86_64-pc-windows-gnu` 向けのビルドも確認。v0.20.8
   - [ ] T057b アクセストークンの期限切れ時に自動で更新する（今はエクスポートが1回失敗し、再実行で認証し直す）
   - [x] T057c 実際のパスと異なる記述を直す: `auth.rs` のコメントとエラーメッセージの `~/.config`（macOS は `~/Library/Application Support`）、`part_namer.rs` のコメントのファイル名の例 — 2026-12-19
      - 対応: `get_credentials_path` / `get_config_path` のコメントを `$XDG_CONFIG_HOME` と OS ごとの設定ディレクトリの説明にした。OAuth 設定の読み込みに失敗したときのエラーメッセージは、実際に読むパス（`config_path`）を表示する形にした。`part_namer.rs` の例を `"トレント_根_0"` にした（コードとテストの形式 `{名前}_{部位名}_{連番}` に合わせた）。エラーメッセージを比べるテストはなし。v0.20.7
- [x] T058 `-l 0` / `lv:0` でランク制のスペルがヒットする不具合を直す（T056a で発見）— 2026-12-15
   - 原因: `rust/core/src/query.rs` の `extract_spell_level` は、`value` / `value+` がないスペルに `0` を返す。`spell_find_multi` はこの値を指定のレベルと比べるので、`gm spell palette -l 0` や TUI の `lv:0` でランク制のスペルが一致する
   - 期待する動作: `-l` は `Lv.kind` が `value` / `value+` のスペルだけを対象にする（`README.md`、`DESIGN_GUIDE.md` の記述どおり）
   - 備考: レベル 0 のスペルの実在は未確認（2026-11-09 Operator）。`extract_spell_level` が `0` を返すことを確かめるテスト（`test_extract_spell_level_returns_zero_for_rank_spells`）があるので、直し方に合わせて見直す
   - 対応: `extract_spell_level` を `Option<SpellLevelReq>`（`Exact` = `value` / `AtMost` = `value+`）を返す形にし、ランク制・Lv なし・整数でない値は `None` にした。`spell_find_by_level` と `spell_find_multi` は `spell_level_matches` で判定する（2026-12-15 Operator 承認）。テストを `test_extract_spell_level_returns_none_for_rank_spells` に見直し、`test_level_zero_does_not_match_rank_spells` を追加。v0.20.3
- [x] T059 `Lv.kind` が `value+` のスペルを `-l` で「指定のレベル以下」なら一致させる（T056b で発見、Operator 判断）— 2026-12-15
   - 現状: `rust/core/src/query.rs` の `spell_find_multi` は完全一致で、`value+` が 5 のスペルは `-l 7` でヒットしない。`DESIGN_GUIDE.md` の「`Lv.kind` の種類と検索の動作」が正しい仕様
   - TUI の `lv:` も同じ関数を使うので、動作が変わる。`README.md` の `-l`（完全一致）の説明も合わせて直す
   - 対応: `spell_level_matches` で `AtMost`（`value+`）を `v <= level` で判定。`value` は完全一致のまま。境界のテスト（`test_value_plus_matches_level_or_above`、4/5/6）を追加。`README.md` の `-l` と `lv:` の説明を修正（`TUI_DESIGN.md` は `-l` を参照するだけなので変更なし）。v0.20.4
   - TUI のヘルプ（`rust/app/src/tui/help.rs` の検索構文）に `value+` の一致条件の行を追加（2026-12-15 Operator）。v0.20.5
   - Operator の確認項目（実データ）: `value+` のスペル（値を v とする）が `gm spell find -l <n>` / TUI の `lv:<n>` で n ≥ v のときに出て、n < v のときに出ないこと、ランク制のスペルが `-l 0` / `lv:0` で出ないこと
   - 確認結果（2026-12-15 Operator）: `value+` 以外は確認済み。`value+` は実データにないため未確認
- [x] T060 Google Sheets の空き行がないときにエラーにする（T056b で発見）— 2026-12-19
   - 現状: `rust/core/src/export/sheets_api.rs` の `find_empty_row` は空きがなくても 1001 行目を返し、`SheetsApiError::NoEmptyRows` にならない。直したら `DESIGN_GUIDE.md` の「エラー処理」も更新する
   - 対応: 行を決める処理を `first_empty_odd_row` に切り出し、候補の行が 1000 行目（`SEARCH_LAST_ROW`）を超えたら `NoEmptyRows` を返すようにした。空きがあるときの結果は変えていない。空きあり（0/1/2/996 → 3/5/5/999）と空きなし（997/998）のテストを追加。`DESIGN_GUIDE.md` の「エラー処理」を修正。v0.20.9
   - 備考: 開始行が 1000 行目以下でも、モンスターの行数ぶん書くと 1000 行目を超えることがある。これは今回の範囲外
- [x] T061 `部位数` の扱いを決める（T056b で発見）— 2026-12-15
   - 背景: 同じ部位の持ち方は、要素を分けるデータと1要素に `部位数` を書くデータの両方がある（2026-11-09 Operator）。Google Sheets と Udonarium の出力は要素の数だけで、`部位数` を見ていない
   - 決定: データは同じ部位を1要素にまとめて `部位数` を書く。出力は要素ごとに1組だけで、`部位数` ぶん増やさない（2026-12-15 Operator）。コードの動作は変えない
   - `DESIGN_GUIDE.md` の Google Sheets の例を合わせた（部位 B（`部位数` 2）の期待出力を3〜6行目の4行に）
- [x] T062 コードの古いコメントなどを整理する（T056b で発見、動作は変えない）— 2026-12-19
   - `rust/core/src/export/udonarium/data_transformer.rs`: 抵抗力の「コア部位のみ」のコメントと、中身が同じ `if` の分岐
   - `rust/core/src/export/palette.rs`: `format_target` のコメントのエリア形式（実際は `対象.エリア.*`）
   - `rust/core/src/lib.rs`: 存在しない `schema/spell_array.json` への参照
   - 対応: 抵抗力のコメントを「全部位で共通」にし、`if` の分岐をやめて値を直接入れた。`format_target` のコメントの例を `{"kind": "エリア", "エリア": {...}}` の形にした。`lib.rs` の参照の行は削除。v0.20.6
- [x] T063 TUI の詳細ペインの `movein` の表示を直す（T056b で発見）— 2026-12-15
   - 現状: `rust/app/src/tui/format.rs` は常に「水中」と表示するが、`movein` はモンスターによって飛行・水中・土中などになる（2026-11-09 Operator）。`TUI_DESIGN.md` の記述も合わせて直す
   - 案B を採用（2026-12-15 Operator）: `movein_des` を種類のラベルにする（`地上 15  /  飛行 22`）。`movein_des` が空なら「その他」、`movein` が -1 なら後半を出さない
   - 追加の指示（2026-12-15 Operator）: `moveon_des` も種類のラベルにする（`四足 15`）。空なら「地上」、`moveon` が -1 なら `地上 -`
   - `format.rs` に `movement_line()` を追加、テストを更新・追加。`TUI_DESIGN.md` の例と表を修正。v0.20.2
   - Operator の確認項目（疑似端末）: 詳細ペインの移動速度の行が、`movein_des` あり・空・`movein` -1 の各モンスターで上の形になり、狭い幅でも崩れないこと
   - 確認結果（2026-12-15 Operator）: 確認済み

## 🚮 中止・置き換え
- [ ] T007 データ分析機能の実装（不要と判断）— 2025-09-14
- [ ] T035.5 スペルの select コマンド（T038 に置き換え）— 複数のフィルタで出力する palette コマンドに統合
- [ ] T065 ビブリオマンサー（取り消し）— 2026-12-20
   - 理由: 既存のランク制の魔法と構造が同じで、データを入れるだけで扱えるため（2026-12-20 Operator）
   - 元の説明: レベルはランク制（`Lv.kind` が `rank`、現時点で最大ランク5）。今の `Lv` 構造で扱える見込み（2026-12-19 Operator、2026-12-20 訂正）

---

## ⚠️ 既知の問題と技術的負債

### ✅ 解決済み: `gm monster add` / `delete` が全ファイルの内容を最初のファイルへ保存する
- **場所**: `rust/app/src/commands/monster.rs` - `handle_add` / `handle_delete`
- **状況**: ✅ 解消（2026-11-01、T052 / 0.17.1。対象のモンスターを含むファイルだけを読み書きする）。2026-11-01 に T050 の検討中に発見・再現確認
- **内容**: 設定の全モンスターファイルを `load_multiple_json_arrays` でまとめて読み込み、その配列を `data_paths[0]` に保存している。モンスターのデータファイルを複数設定していると、2つ目以降の内容が1つ目のファイルにも書き込まれ重複する（2ファイル構成で `delete` を実行し、2つ目の内容が1つ目へ複製されることを確認）
- **影響**: データファイルを1つだけ使っている場合は問題なし
- **対応案**: 対象のモンスターを含むファイルだけを読み書きする（追加は最初のファイル、または指定したファイルへ）

### ✅ 解決済み: I/O テスト - スペルの複数ファイル読み込み（T036.5）
- **場所**: `rust/core/src/io.rs` - `test_load_multiple_spells_json_arrays*`（2件のテスト）
- **状況**: ✅ 修正済み（2025-12-19）
- **解決の詳細**:
  - 原因: テストの JSON が古いフィールド名（School、フラットな Lv/MP、Target）を使っていた
  - 修正: 実際の Spell 構造体のスキーマに合わせ、テストデータを正しいネストに更新
  - テスト結果: 両方のテストが通るようになった ✅
  - 影響: I/O テスト 49 件すべて通過、core のテスト 212/212 件通過
- **備考**: スキーマへの準拠を確認済み。スペルの入出力はテストで完全に確認され、動作している。

---

## 🧪 決定事項とリンク
- CLI のコマンド名: `gm`
- 入出力の方針: **標準出力が既定**、エラーは stderr
- セキュリティ: 開発中は復号し、機密データには暗号化を必須にする
- データの対象: JSON ベースのデータファイル。**将来の拡張を検討中**
- Phase 2.5 のエクスポート先: JSON（ファイルベース）+ Google Sheets（OAuth 2.0 によるクラウドベース）
- CSV へのエクスポートはしない（データの受け渡しには JSON が適している）
- エクスポートはユーザーが手動で実行し、自動化は不要
- OAuth 2.0: Google Sheets の設定は初回のみで、認証情報はローカルに保存する

### スペルのパレットの射程フィールドの仕様
- **問題**: パレットの出力には "射程" フィールドが含まれるが、実装はフィールド名の完全一致を前提にしている
- **明確化**: "射程" と "射程(m)" のどちらでもよく、フィールド名の完全一致は求めない
- **影響**: サンプルデータの検証とパレットの生成は、どちらの形式も受け付ける必要がある
- **状況**: ✅ DESIGN_GUIDE.md を更新済み（774行目）。T038 で柔軟な射程フィールドの検出を実装済み
- **実装**: "射程" と "射程(m)" の両方のフィールド名を確認する format_range() ヘルパー

### スペルのパレットの検索の動作
- **変更前**: `gm spell palette <name>` はスペル名の完全一致が必要だった
- **要望**: 部分一致 / あいまい一致に変更する（`gm spell find` と同様）
- **影響**: ユーザー体験が向上し、find/list コマンドの動作とそろう
- **状況**: ✅ T038 で実装済み（`gm spell palette -n` の部分一致）
