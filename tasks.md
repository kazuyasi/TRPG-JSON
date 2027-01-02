# タスクボード

## 🧭 メタ情報
- プロジェクト: TRPG-JSON
- 最終更新: 2027-01-02 JST（T041a のスキルの項目をすべて決定し文書化）
- 担当: kazuyasi（仕様・承認・git 操作）/ Claude（提案・実装・テスト）
- 状況: Phase 2.5 完了（T013-T027）。Phase 3 完了（T028-T037）。Phase 3.5 完了（T038-1/2/final）。Phase 3.6 完了（T038.6、T040、T040.5）。Phase 3.7 完了（T046、T047）。エラーメッセージの改善と統計コマンドにより UX の改善が完了。Phase 4 は進行中（T042、T043、T048〜T054、T057、T064、T066 は完了。T041、T044、T045 は未完了。T041a はスキーマ案の項目をすべて決定。コードは未実装。T065 は取り消し）。ワークスペースのバージョン継承を設定済み。テストスイート: 全 453 件（core 271 + app 182）。`cargo clippy --all-targets` のエラーは 0 件（T067）、`collapsible_if` の警告も 0 件（T068。ほかの警告は残っている）。使っていない依存クレート 7 件を外した（T069）。
- 整理: 2026-12-20。Phase 3.7 以前の完了履歴は git の 0f33324 以前を参照

---

## 🔥 最優先
- 現在の最優先タスクはなし。次の候補は「進行中」の節を参照

## 🚧 進行中
- T041a スキル: スキーマ案の項目はすべて決定済み。次は実装（進め方は未定）
- 次の候補（Phase 4 内）: T041 / T045。どちらもデータ形式の決定が先（T056 で見つかったものは T057 の完了ですべて終わった）
- Phase 4 の次の優先順位（2026-12-19 Operator）: 魔法の2系統が先、スキルと流派が後。魔法の2系統は T064 の完了と T065 の取り消しで終わったので、残りは次のとおり
   1. T041a スキル / T041b 流派

---

## 📋 Future Phases (Post Phase 3)

### Phase 4: 高度な機能
- [ ] T041 Phase 4: スキルシステムの実装（流派特技）
   - スキルと流派は構成が違うため、2つのタスクに分ける（2026-12-19 Operator）。優先順位は T064 の後
   - [ ] T041a スキル
      - 範囲: 特技に限らず、呪歌なども含む。流派は T041b で扱う
      - 最初の一歩（2026-12-31）: スキーマ案を `DESIGN_GUIDE.md` の「スキルの項目（案）」に書いた。コードの変更はなし
      - 決定済み（2026-12-31 Operator）: 種類とバリアントは `school` / `schoolVariant`。`基礎楽素` と `追加楽素` は種類ごとの個数を持つオブジェクト。`巧奏値` は整数。項目が欠けていても読み込みは止めない
      - 決定済み（2027-01-01 Operator）: 項目名は `コスト`。種類（`MP`、`HP`、`カード`、`楽素`、`アイテム`）をキーにしたオブジェクトで、書いてあるものは全部払う。コストがなければ `コスト` ごと省く。書き方は `DESIGN_GUIDE.md` の「コストの書き方」。コードの変更はなし
      - 決定済み（2027-01-02 Operator）: `歌唱` は真偽値、`ペット` は名前の配列、`効果発生条件` は `基礎楽素` と同じ書き方。呪歌の `schoolVariant` は「呪歌」と「終律」の2つ。`reference` は任意で置く。スペルの書き方が文書とサンプルで違う点は、サンプルに合わせる。書き方は `DESIGN_GUIDE.md` の「呪歌の項目の書き方」と「呪歌と終律の項目の違い」。コードの変更はなし
      - 決定済み（2027-01-02 Operator）: `前提`、`対応`、`適用部位` は騎芸の項目。`前提` は文字列、`対応` は騎獣の名前の配列（`ペット` と同じ書き方）、`適用部位` は文字列。騎芸にコストはない。常時適用のスキルは `常時` を `true` にし、`補助` や `準備` とは同時に付かない
      - 決定済み（2027-01-02 Operator）: `常時` のスキルには `対象` と `時間` を書かない。必須の項目が欠けたら警告を出し、一覧では `-` と表示する。`準備` は真偽値、`形状`、`抵抗`、`属性` は文字列（`形状` と `抵抗` はスペルで使う値を目安にする）
      - 残り: 実装。未決の項目はなし
   - [ ] T041b 流派
- [x] T042 Phase 4: ランク制の魔法システムの実装（ランク制魔法）— 2026-12-26
   - 完了条件（すべて満たした。Operator が実データで確認済み）
      1. ✅ CLI の検索: `gm spell find` の `-r` でランク制のスペルを探せる
      2. ✅ チャットパレット: `gm spell palette` の `-r` でランク制のスペルを出力できる
      3. ✅ TUI: 一覧の Lv 列（`R2` など）と詳細の見出し（`ランク2` など）にランクが出る
   - 結果: 実装済みの機能で条件を満たしていたので、コードの変更はなし。TUI の検索構文 `rank:<n>` は未実装のため T066 に分けた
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
- [ ] T045 Phase 4: スキルの CLI コマンド（gm skill find/list/palette）
   - ランク制魔法の CLI は `gm spell` の `-r` で対応済みなので、このタスクから外した（2026-12-26 Operator）
   - 方針（2026-11-09 Operator 確認）: 特技は `format_magic_category` を通さず、判定の式も別に定める。2文字の特技に「魔法」が付くのを避けるため、スペルの「2文字なら魔法」のルールは変えない
- [x] T064 Phase 4: 拡張素材を持つレベル制の魔法 — 2026-12-26
   - 完了条件（すべて満たした）
      1. ✅ スキーマ: `DESIGN_GUIDE.md` に `拡張` の形を書く
      2. ✅ サンプル: `data/sample/spells_sample.json` に拡張つきのスペルを置く
      3. ✅ テスト: 読み書きで残ること、検索とチャットパレットの対象外であること、詳細ペインの表示を確かめる
      4. ✅ 詳細ペインの表示: TUI のスペルの詳細ペインに「拡張」を表示する
   - 入力の決まり（必須の項目、個数は1以上など）は TRPG-DATA に置く。TRPG-JSON では検証しない
   - スキーマは決定済み: `DESIGN_GUIDE.md` の「拡張のフィールド（`拡張`）」（2026-12-19 Operator）。どの系統のスペルにも置け、検索とチャットパレットの対象外
   - 最初の一歩（2026-12-20）: `data/sample/spells_sample.json` に拡張を2要素持つスペル `Magic_70001`（素材 `Material_A` / `Material_B`）を追加。テストを3件追加: 読み書きしても拡張が残る（`io.rs` の `test_spell_extension_survives_save_and_load`）、チャットパレットに拡張が出ない（`palette.rs` の `test_palette_excludes_extension`）、拡張の素材名・効果の文字で検索しても一致しない（`query.rs` の `test_extension_text_is_not_searched`）。コードの変更なしで通る
   - 詳細ペインの表示（2026-12-26）: `format.rs` の `spell_sections` で「効果」の下に「拡張」の節を足し、1要素を1行で `素材A×2: 増える効果` の形にした。欠けた項目は `-`。`拡張` がない・空・配列でないときは節を出さない。読み込み、検索、チャットパレットは変えていない。テストを3件追加（2要素、項目の欠け、拡張なし）。v0.21.0
   - Operator の確認項目（実端末、`gm tui` のスペルタブ）
      1. 拡張つきのスペルを選ぶと【効果】の下に【拡張】が1要素1行で出ること: 確認待ち（拡張データの入力後）
      2. `×` のところで表示がずれないこと: 確認待ち（拡張データの入力後）
      3. ✅ 拡張のないスペルでは【拡張】が出ないこと（2026-12-26 Operator 確認済み）
- [x] T066 Phase 4: TUI の検索構文 `rank:<n>`（T042 から分けた）— 2026-12-27
   - スペルタブの検索バーで、CLI の `-r` と同じくランクの完全一致で絞り込む（別名 `r:<n>`）。仕様は `TUI_DESIGN.md` §5 の段階3。`var:` `god:` は対象外で、今までどおりエラー
   - 対応: `query.rs` の `SpellQuery` に `rank` を足し、core の `spell_find_multi` に渡す（core は変更なし）。`lv:` との同時指定は CLI と同じくエラーにした（設計書の「`lv` を優先」から変更）。ヒット 0 件の条件一覧とヘルプの「検索構文」にも `rank` を出す。テストを5件追加し、「`rank:2` はまだ使えない」とする既存のテストを書き換えた。v0.22.0
   - Operator の確認項目（実端末、`gm tui` のスペルタブ、2026-12-27 Operator 確認済み。3項目とも問題なし）
      1. `rank:2` と `r:2` で、Lv 列が `R2` のスペルだけが出ること
      2. `lv:3 rank:2` で検索バーが黄色になり、`[lv: と rank: は同時に指定できません]` が出ること
      3. `?` のヘルプの「検索構文」に `rank:<n> / r:<n>` が出て、表示がずれないこと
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
- [x] T057 Google 認証まわりの改善（T056a で発見）— 2026-12-27
   - 背景: `README.md` は現在の動作に合わせて直したが、次の点はコード側を改善する余地がある
   - [x] T057a `credentials.json` の権限を制限する（`rust/core/src/export/auth.rs` の `save_credentials` は `fs::write` のみ）— 2026-12-19
      - 対応: `fs::write` を `OpenOptions` に置き換えた。Unix では `mode(0o600)` で作成し、既存のファイルは中身を書く前にファイルハンドルで `set_permissions(0o600)` する（どちらも `#[cfg(unix)]`）。新しい中身が 600 より広い権限のファイルに書かれる時間はない。Windows は従来どおり。新規作成と既存 644 の上書きの Unix 限定テストを追加。`x86_64-pc-windows-gnu` 向けのビルドも確認。v0.20.8
   - [x] T057b 保存済みの認証情報が期限切れのとき、エクスポートを失敗で終わらせず、再認証して続ける — 2026-12-27
      - 方針の変更: refresh_token による自動更新は実装しない。使う頻度が低く、Google 側のアプリが「テスト」状態だと refresh_token も7日で切れ、効果が小さいため
      - 対応: `google_sheets.rs` に `ensure_credentials` を切り出し、期限切れ（`TokenRefreshFailed`）なら表示してから `authenticate()` を呼んで続ける。再認証の失敗は初回の認証と同じエラー。JSON の破損などの扱いは変えていない。テストを4件追加。v0.22.1
      - テストの修正: エクスポートの既存のテスト2件が利用者の `credentials.json` を読み、なければブラウザを開く作りだったので、一時ディレクトリと差し替えた認証を使う形にした
      - Operator の確認項目（実際の Google 認証）: 期限切れの状態で `--export sheets` を実行すると、期限切れの表示のあとブラウザが開き、認証後にそのまま書き込みまで終わること
      - 確認結果（2026-12-28 Operator）: 確認済み。期限切れの状態から、1回の実行で認証依頼が出て、書き込みまで終わった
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
- [x] T067 `cargo clippy` のエラー（`never_loop`）を直す（動作は変えない）— 2026-12-28
   - 対応: `rust/core/src/export/auth.rs` の `start_callback_server` で、`incoming_requests().take(1)` のループをやめ、`server.recv()` で1件だけ受け取る形にした。応答とエラーの文言は変えていない。v0.22.2
   - 対象外: clippy の警告（warning）
- [x] T068 `cargo clippy` の警告のうち `collapsible_if` 20 件を直す（動作は変えない）— 2026-12-29
   - 対応: `cargo clippy --fix` の自動修正で、重ねた `if` を `&&` でつないだ1つの `if` にまとめた。変えたのは core の `json.rs` / `palette.rs` / `query.rs` / `stats.rs` と、app の `monster.rs` / `spell.rs`。v0.22.3
   - 追加の対応（2026-12-29 Operator）: 自動修正で残った字下げのずれを、まとめた `if` だけ手で直した。v0.22.4
   - 対象外: ほかの警告（未使用の依存など）
- [x] T069 使っていない依存クレートを外す（動作は変えない）— 2026-12-30
   - 対応: `rust/core/Cargo.toml` から `google-sheets4` / `oauth2` / `yup-oauth2` / `hyper` / `hyper-util` / `futures`、`rust/app/Cargo.toml` から `toml` を外した。ソースコードで使われていないことは検索で確認した。v0.22.5
   - 残したもの: core の `toml`（`config.rs` の `toml::from_str` で使っている）
   - 対象外: ほかの clippy の警告

## 🚮 中止・置き換え
- [ ] T007 データ分析機能の実装（不要と判断）— 2025-09-14
- [ ] T035.5 スペルの select コマンド（T038 に置き換え。T038 の履歴は git を参照（最後に残っていたコミット: 0f33324））— 複数のフィルタで出力する palette コマンドに統合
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
- **状況**: ✅ 修正済み（2025-12-19）。T036.5 の履歴は git を参照（最後に残っていたコミット: 0f33324）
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
- **状況**: ✅ DESIGN_GUIDE.md を更新済み（774行目）。T038 で柔軟な射程フィールドの検出を実装済み（T038 の履歴は git を参照（最後に残っていたコミット: 0f33324））
- **実装**: "射程" と "射程(m)" の両方のフィールド名を確認する format_range() ヘルパー

### スペルのパレットの検索の動作
- **変更前**: `gm spell palette <name>` はスペル名の完全一致が必要だった
- **要望**: 部分一致 / あいまい一致に変更する（`gm spell find` と同様）
- **影響**: ユーザー体験が向上し、find/list コマンドの動作とそろう
- **状況**: ✅ T038 で実装済み（`gm spell palette -n` の部分一致）（T038 の履歴は git を参照（最後に残っていたコミット: 0f33324））
