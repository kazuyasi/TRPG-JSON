use crate::{Monster, Spell};

/// 名前でモンスターを検索（部分マッチ）
pub fn find_by_name<'a>(monsters: &'a [Monster], name: &str) -> Vec<&'a Monster> {
    monsters
        .iter()
        .filter(|m| m.name.contains(name))
        .collect()
}

/// レベルでモンスターを検索（完全一致）
pub fn find_by_level<'a>(monsters: &'a [Monster], level: i32) -> Vec<&'a Monster> {
    monsters
        .iter()
        .filter(|m| m.level == level)
        .collect()
}

/// カテゴリでモンスターを検索（完全一致）
pub fn find_by_category<'a>(monsters: &'a [Monster], category: &str) -> Vec<&'a Monster> {
    monsters
        .iter()
        .filter(|m| m.category == category)
        .collect()
}

/// 複合検索（名前、レベル、カテゴリの条件を組み合わせ）
pub fn find_multi<'a>(
    monsters: &'a [Monster],
    name: Option<&str>,
    level: Option<i32>,
    category: Option<&str>,
) -> Vec<&'a Monster> {
    monsters
        .iter()
        .filter(|m| {
            // 名前フィルタ
            if let Some(n) = name {
                if !m.name.contains(n) {
                    return false;
                }
            }
            // レベルフィルタ
            if let Some(l) = level {
                if m.level != l {
                    return false;
                }
            }
            // カテゴリフィルタ
            if let Some(c) = category {
                if m.category != c {
                    return false;
                }
            }
            true
        })
        .collect()
}

/// 完全一致で名前を検索
pub fn find_by_exact_name<'a>(monsters: &'a [Monster], name: &str) -> Option<&'a Monster> {
    monsters
        .iter()
        .find(|m| m.name == name)
}

// ============================================================================
// Spell Query Functions
// ============================================================================

/// スペルを名前で検索（部分マッチ）
pub fn spell_find_by_name<'a>(spells: &'a [Spell], name: &str) -> Vec<&'a Spell> {
    spells
        .iter()
        .filter(|s| s.name.contains(name))
        .collect()
}

/// スペルを系統で検索（完全一致）
pub fn spell_find_by_school<'a>(spells: &'a [Spell], school: &str) -> Vec<&'a Spell> {
    spells
        .iter()
        .filter(|s| s.school == school)
        .collect()
}

/// スペルをレベルで検索
/// Lv.kind: "value" または "value+" のスペルだけを対象にする（ランク制は一致しない）
pub fn spell_find_by_level<'a>(spells: &'a [Spell], level: i32) -> Vec<&'a Spell> {
    spells
        .iter()
        .filter(|s| spell_level_matches(s, level))
        .collect()
}

/// スペルをランクで検索（完全一致）
/// Lv.kind: "rank" のスペルを検索
pub fn spell_find_by_rank<'a>(spells: &'a [Spell], rank: i32) -> Vec<&'a Spell> {
    spells
        .iter()
        .filter(|s| has_rank_field(s) && extract_spell_rank(s) == rank)
        .collect()
}

/// スペルを schoolVariant で検索（完全一致）
pub fn spell_find_by_school_variant<'a>(spells: &'a [Spell], school_variant: &str) -> Vec<&'a Spell> {
    spells
        .iter()
        .filter(|s| {
            if let Some(sv) = extract_school_variant(s) {
                sv == school_variant
            } else {
                false
            }
        })
        .collect()
}

/// スペルを god で検索（完全一致）
pub fn spell_find_by_god<'a>(spells: &'a [Spell], god: &str) -> Vec<&'a Spell> {
    spells
        .iter()
        .filter(|s| {
            if let Some(g) = extract_god(s) {
                g == god
            } else {
                false
            }
        })
        .collect()
}

/// スペルの習得レベルの条件（`Lv.kind` が "value" / "value+" のもの）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SpellLevelReq {
    /// `Lv.kind: "value"`: 固定のレベル
    Exact(i32),
    /// `Lv.kind: "value+"`: 最低レベル
    AtMost(i32),
}

/// Spell オブジェクトから Lv を抽出
/// Lv.kind: "value" または "value+" の場合のみ返す（ランク制・Lv なし・値が整数でないものは None）
fn extract_spell_level(spell: &Spell) -> Option<SpellLevelReq> {
    let obj = spell.extra.get("Lv")?.as_object()?;
    if let Some(value) = obj.get("value") {
        return Some(SpellLevelReq::Exact(value.as_i64()? as i32));
    }
    if let Some(value) = obj.get("value+") {
        return Some(SpellLevelReq::AtMost(value.as_i64()? as i32));
    }
    None
}

/// スペルが指定のレベルに一致するか（`-l` / `lv:` の判定）
/// "value" は完全一致、"value+" は値が指定のレベル以下なら一致する
fn spell_level_matches(spell: &Spell, level: i32) -> bool {
    match extract_spell_level(spell) {
        Some(SpellLevelReq::Exact(v)) => v == level,
        Some(SpellLevelReq::AtMost(v)) => v <= level,
        None => false,
    }
}

/// Spell オブジェクトから rank を抽出
/// Lv.kind: "rank" の場合のみ値を返す
fn extract_spell_rank(spell: &Spell) -> i32 {
    if let Some(lv_obj) = spell.extra.get("Lv") {
        if let Some(obj) = lv_obj.as_object() {
            if let Some(rank) = obj.get("rank") {
                return rank.as_i64().unwrap_or(0) as i32;
            }
        }
    }
    0
}

/// Spell オブジェクトが rank フィールドを持つかチェック
/// Lv.kind: "rank" の場合のみ true を返す
fn has_rank_field(spell: &Spell) -> bool {
    if let Some(lv_obj) = spell.extra.get("Lv") {
        if let Some(obj) = lv_obj.as_object() {
            return obj.contains_key("rank");
        }
    }
    false
}

/// Spell オブジェクトから schoolVariant を抽出
fn extract_school_variant(spell: &Spell) -> Option<&str> {
    spell.extra.get("schoolVariant")?.as_str()
}

/// Spell オブジェクトから god を抽出
fn extract_god(spell: &Spell) -> Option<&str> {
    spell.extra.get("god")?.as_str()
}

/// スペルを複合検索（名前、系統、レベル/ランク、schoolVariant、godの条件を組み合わせ）
/// level と rank は相互排他的（両方指定された場合、level が優先される）
pub fn spell_find_multi<'a>(
    spells: &'a [Spell],
    name: Option<&str>,
    school: Option<&str>,
    level: Option<i32>,
    rank: Option<i32>,
    school_variant: Option<&str>,
    god: Option<&str>,
) -> Vec<&'a Spell> {
    spells
        .iter()
        .filter(|s| {
            // 名前フィルタ
            if let Some(n) = name {
                if !s.name.contains(n) {
                    return false;
                }
            }
            // 系統フィルタ
            if let Some(sch) = school {
                if s.school != sch {
                    return false;
                }
            }
            // レベルフィルタ（level優先）
            if let Some(l) = level {
                if !spell_level_matches(s, l) {
                    return false;
                }
            } else if let Some(r) = rank {
                // ランクフィルタ（levelが指定されていない場合のみ）
                if !has_rank_field(s) || extract_spell_rank(s) != r {
                    return false;
                }
            }
            // schoolVariant フィルタ
            if let Some(sv) = school_variant {
                if extract_school_variant(s) != Some(sv) {
                    return false;
                }
            }
            // god フィルタ
            if let Some(g) = god {
                if extract_god(s) != Some(g) {
                    return false;
                }
            }
            true
        })
        .collect()
}

/// スペルを完全一致で名前から検索
pub fn spell_find_by_exact_name<'a>(spells: &'a [Spell], name: &str) -> Option<&'a Spell> {
    spells
        .iter()
        .find(|s| s.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json;

    fn sample_monsters() -> Vec<Monster> {
        let json_data = r#"[
            {
                "Category": "蛮族",
                "Lv": 6,
                "Revision": 2.5,
                "data": "TEST001",
                "illust": "",
                "movein": 22,
                "movein_des": "飛行",
                "moveon": 22,
                "moveon_des": "",
                "name": "魔法使い系の敵",
                "part": [
                    {
                        "HP": 48,
                        "MP": 75,
                        "name": "",
                        "コア": true,
                        "命中力": 15,
                        "回避力": 15,
                        "打撃点": 6,
                        "部位数": 1,
                        "部位特殊能力": "",
                        "防護点": 5
                    }
                ],
                "備考": "",
                "先制値": 14,
                "共通特殊能力": "飛行",
                "弱点": "属性ダメージ",
                "弱点値": 17,
                "生命抵抗力": 16,
                "知名度": 14,
                "精神抵抗力": 16
            },
            {
                "Category": "蛮族",
                "Lv": 3,
                "Revision": 2.5,
                "data": "TEST002",
                "illust": "",
                "movein": 10,
                "movein_des": "歩行",
                "moveon": 10,
                "moveon_des": "",
                "name": "小型人型敵",
                "part": [
                    {
                        "HP": 20,
                        "MP": 10,
                        "name": "",
                        "コア": true,
                        "命中力": 10,
                        "回避力": 10,
                        "打撃点": 3,
                        "部位数": 1,
                        "部位特殊能力": "",
                        "防護点": 2
                    }
                ],
                "備考": "",
                "先制値": 8,
                "共通特殊能力": "",
                "弱点": "属性ダメージ",
                "弱点値": 12,
                "生命抵抗力": 10,
                "知名度": 8,
                "精神抵抗力": 10
            },
            {
                "Category": "魔法生物",
                "Lv": 6,
                "Revision": 2.5,
                "data": "TEST003",
                "illust": "",
                "movein": -1,
                "movein_des": "",
                "moveon": -1,
                "moveon_des": "",
                "name": "元素系の敵",
                "part": [
                    {
                        "HP": 40,
                        "MP": -1,
                        "name": "",
                        "コア": true,
                        "命中力": 12,
                        "回避力": 14,
                        "打撃点": 8,
                        "部位数": 1,
                        "部位特殊能力": "",
                        "防護点": 3
                    }
                ],
                "備考": "",
                "先制値": 15,
                "共通特殊能力": "属性",
                "弱点": "属性ダメージ",
                "弱点値": 15,
                "生命抵抗力": 14,
                "知名度": 12,
                "精神抵抗力": 14
            }
        ]"#;

        serde_json::from_str(json_data).expect("Failed to parse sample monsters")
    }

    #[test]
    fn test_find_by_name_single_match() {
        let monsters = sample_monsters();
        let results = find_by_name(&monsters, "小型人型敵");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "小型人型敵");
    }

    #[test]
    fn test_find_by_name_partial_match() {
        let monsters = sample_monsters();
        let results = find_by_name(&monsters, "魔法");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "魔法使い系の敵");
    }

    #[test]
    fn test_find_by_name_no_match() {
        let monsters = sample_monsters();
        let results = find_by_name(&monsters, "存在しないモンスター");
        assert_eq!(results.len(), 0);
    }

    #[test]
    fn test_find_by_level_single_match() {
        let monsters = sample_monsters();
        let results = find_by_level(&monsters, 3);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].level, 3);
        assert_eq!(results[0].name, "小型人型敵");
    }

    #[test]
    fn test_find_by_level_multiple_matches() {
        let monsters = sample_monsters();
        let results = find_by_level(&monsters, 6);
        assert_eq!(results.len(), 2);
        assert!(results.iter().all(|m| m.level == 6));
    }

    #[test]
    fn test_find_by_level_no_match() {
        let monsters = sample_monsters();
        let results = find_by_level(&monsters, 99);
        assert_eq!(results.len(), 0);
    }

    #[test]
    fn test_find_by_category_single_match() {
        let monsters = sample_monsters();
        let results = find_by_category(&monsters, "魔法生物");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "元素系の敵");
        assert_eq!(results[0].category, "魔法生物");
    }

    #[test]
    fn test_find_by_category_multiple_matches() {
        let monsters = sample_monsters();
        let results = find_by_category(&monsters, "蛮族");
        assert_eq!(results.len(), 2);
        assert!(results.iter().all(|m| m.category == "蛮族"));
    }

    #[test]
    fn test_find_by_category_no_match() {
        let monsters = sample_monsters();
        let results = find_by_category(&monsters, "存在しないカテゴリ");
        assert_eq!(results.len(), 0);
    }

    #[test]
    fn test_find_multi_name_only() {
        let monsters = sample_monsters();
        let results = find_multi(&monsters, Some("魔法"), None, None);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "魔法使い系の敵");
    }

    #[test]
    fn test_find_multi_level_only() {
        let monsters = sample_monsters();
        let results = find_multi(&monsters, None, Some(6), None);
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn test_find_multi_category_only() {
        let monsters = sample_monsters();
        let results = find_multi(&monsters, None, None, Some("蛮族"));
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn test_find_multi_name_and_level() {
        let monsters = sample_monsters();
        let results = find_multi(&monsters, Some("魔法"), Some(6), None);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "魔法使い系の敵");
    }

    #[test]
    fn test_find_multi_name_and_level_no_match() {
        let monsters = sample_monsters();
        let results = find_multi(&monsters, Some("小型人型敵"), Some(6), None);
        assert_eq!(results.len(), 0); // 小型人型敵はLv3なので、Lv6での検索ではヒットしない
    }

    #[test]
    fn test_find_multi_all_filters() {
        let monsters = sample_monsters();
        let results = find_multi(&monsters, Some("魔法"), Some(6), Some("蛮族"));
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "魔法使い系の敵");
    }

    #[test]
    fn test_find_multi_all_filters_no_match() {
        let monsters = sample_monsters();
        let results = find_multi(&monsters, Some("魔法"), Some(6), Some("魔法生物"));
        assert_eq!(results.len(), 0); // 魔法使い系は蛮族カテゴリなので、魔法生物での検索ではヒットしない
    }

    #[test]
    fn test_find_multi_no_filters() {
        let monsters = sample_monsters();
        let results = find_multi(&monsters, None, None, None);
        assert_eq!(results.len(), 3); // すべての条件がNoneの場合、すべてのモンスターを返す
    }

    #[test]
    fn test_find_by_exact_name_match() {
        let monsters = sample_monsters();
        let result = find_by_exact_name(&monsters, "小型人型敵");
        assert!(result.is_some());
        assert_eq!(result.unwrap().name, "小型人型敵");
    }

    #[test]
    fn test_find_by_exact_name_no_match() {
        let monsters = sample_monsters();
        let result = find_by_exact_name(&monsters, "存在しないモンスター");
        assert!(result.is_none());
    }

     #[test]
     fn test_find_by_exact_name_partial_no_match() {
         let monsters = sample_monsters();
         let result = find_by_exact_name(&monsters, "小型");
         assert!(result.is_none()); // 部分マッチはしない
     }

     // ========================================================================
     // Spell Query Tests
     // ========================================================================

       fn sample_spells() -> Vec<Spell> {
           let json_data = r#"[
               {
                   "name": "Magic_47438",
                   "school": "MagicCat_1",
                   "Lv": { "kind": "value", "value": 9 },
                   "MP": { "kind": "value", "value": 86 },
                   "effect": "EffectDescription_41410",
                   "対象": { "kind": "個別", "個別": "1体全" }
               },
               {
                   "name": "Magic_33778",
                   "school": "MagicCat_2",
                   "Lv": { "kind": "value", "value": 13 },
                   "MP": { "kind": "value", "value": 15 },
                   "effect": "EffectDescription_75723",
                   "対象": { "kind": "エリア", "エリア": { "value": "1エリア", "半径(m)": 35 } }
               },
               {
                   "name": "Magic_83071",
                   "school": "MagicCat_2",
                   "Lv": { "kind": "value", "value": 3 },
                   "MP": { "kind": "value", "value": 72 },
                   "effect": "EffectDescription_37348",
                   "対象": { "kind": "個別", "個別": "接触点" }
               },
               {
                   "name": "Magic_16470",
                   "school": "MagicCat_1",
                   "Lv": { "kind": "value", "value": 7 },
                   "MP": { "kind": "value", "value": 40 },
                   "effect": "EffectDescription_32293",
                   "対象": { "kind": "個別", "個別": "弾丸" }
               },
               {
                    "name": "Magic_88250",
                    "school": "MagicCat_2",
                    "Lv": { "kind": "value", "value": 7 },
                    "MP": { "kind": "value", "value": 82 },
                    "effect": "EffectDescription_14305",
                    "対象": { "kind": "個別", "個別": "魔法1つ" }
                },
                {
                    "name": "RankMagic_Rank2",
                    "school": "丙系魔法",
                    "Lv": { "kind": "rank", "rank": 2 },
                    "MP": { "kind": "value", "value": 5 },
                    "effect": "Rank 2 magic",
                    "対象": { "kind": "個別", "個別": "1体" }
                },
                {
                    "name": "RankMagic_Rank3",
                    "school": "丙系魔法",
                    "Lv": { "kind": "rank", "rank": 3 },
                    "MP": { "kind": "value", "value": 8 },
                    "effect": "Rank 3 magic",
                    "対象": { "kind": "個別", "個別": "1体" }
                }
            ]"#;

          serde_json::from_str(json_data).expect("Failed to parse sample spells")
      }

     #[test]
     fn test_spell_find_by_name_single_match() {
         let spells = sample_spells();
         let results = spell_find_by_name(&spells, "Magic_47438");
         assert_eq!(results.len(), 1);
         assert_eq!(results[0].name, "Magic_47438");
     }

     #[test]
     fn test_spell_find_by_name_partial_match() {
         let spells = sample_spells();
         let results = spell_find_by_name(&spells, "47438");
         assert_eq!(results.len(), 1); // Magic_47438
     }

     #[test]
     fn test_spell_find_by_name_no_match() {
         let spells = sample_spells();
         let results = spell_find_by_name(&spells, "NonExistent");
         assert_eq!(results.len(), 0);
     }

     #[test]
     fn test_spell_find_by_school_single_match() {
         let spells = sample_spells();
         let results = spell_find_by_school(&spells, "MagicCat_1");
         assert_eq!(results.len(), 2); // Magic_47438, Magic_16470
         assert!(results.iter().all(|s| s.school == "MagicCat_1"));
     }

     #[test]
     fn test_spell_find_by_school_multiple_match() {
         let spells = sample_spells();
         let results = spell_find_by_school(&spells, "MagicCat_2");
         assert_eq!(results.len(), 3); // Magic_33778, Magic_83071, Magic_88250
         assert!(results.iter().all(|s| s.school == "MagicCat_2"));
     }

     #[test]
     fn test_spell_find_by_school_no_match() {
         let spells = sample_spells();
         let results = spell_find_by_school(&spells, "NonExistent");
         assert_eq!(results.len(), 0);
     }

     #[test]
     fn test_spell_find_by_level_single_match() {
         let spells = sample_spells();
         let results = spell_find_by_level(&spells, 13);
         assert_eq!(results.len(), 1);
         assert_eq!(results[0].name, "Magic_33778");
     }

     #[test]
     fn test_spell_find_by_level_multiple_match() {
         let spells = sample_spells();
         let results = spell_find_by_level(&spells, 7);
         assert_eq!(results.len(), 2); // Magic_16470, Magic_88250
     }

     #[test]
     fn test_spell_find_by_level_no_match() {
         let spells = sample_spells();
         let results = spell_find_by_level(&spells, 99);
         assert_eq!(results.len(), 0);
     }

     #[test]
     fn test_spell_find_multi_name_only() {
         let spells = sample_spells();
         let results = spell_find_multi(&spells, Some("47438"), None, None, None, None, None);
         assert_eq!(results.len(), 1); // Magic_47438
     }

    #[test]
    fn test_spell_find_multi_name_and_school() {
        let spells = sample_spells();
        let results = spell_find_multi(&spells, Some("47438"), Some("MagicCat_1"), None, None, None, None);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "Magic_47438");
    }

    #[test]
    fn test_spell_find_multi_level_only() {
        let spells = sample_spells();
        let results = spell_find_multi(&spells, None, None, Some(7), None, None, None);
        assert_eq!(results.len(), 2); // Magic_16470 と Magic_88250
    }

    #[test]
    fn test_spell_find_multi_name_and_school_no_match() {
        let spells = sample_spells();
        let results = spell_find_multi(&spells, Some("Magic_4"), Some("MagicCat_2"), None, None, None, None);
        assert_eq!(results.len(), 0); // Magic_47438は MagicCat_1
    }

    #[test]
    fn test_spell_find_multi_all_filters() {
        let spells = sample_spells();
        let results = spell_find_multi(&spells, Some("Magic_"), Some("MagicCat_1"), Some(9), None, None, None);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "Magic_47438");
    }

    #[test]
    fn test_spell_find_multi_all_filters_no_match() {
        let spells = sample_spells();
        let results = spell_find_multi(&spells, Some("Magic_"), Some("MagicCat_1"), Some(13), None, None, None);
        assert_eq!(results.len(), 0); // MagicCat_1 の Lv 13 はない
    }

    #[test]
    fn test_spell_find_multi_no_filters() {
        let spells = sample_spells();
        let results = spell_find_multi(&spells, None, None, None, None, None, None);
        assert_eq!(results.len(), 7); // すべてのスペルを返す
    }

     #[test]
     fn test_spell_find_by_exact_name_match() {
         let spells = sample_spells();
         let result = spell_find_by_exact_name(&spells, "Magic_47438");
         assert!(result.is_some());
         assert_eq!(result.unwrap().name, "Magic_47438");
     }

     #[test]
     fn test_spell_find_by_exact_name_no_match() {
         let spells = sample_spells();
         let result = spell_find_by_exact_name(&spells, "NonExistent");
         assert!(result.is_none());
     }

    #[test]
    fn test_spell_find_by_exact_name_partial_no_match() {
        let spells = sample_spells();
        let result = spell_find_by_exact_name(&spells, "Magic_3");
        assert!(result.is_none()); // 部分マッチはしない
    }

    // ========== Rank-based filtering tests ==========

    #[test]
    fn test_spell_find_by_rank_single_match() {
        let spells = sample_spells();
        let results = spell_find_by_rank(&spells, 2);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "RankMagic_Rank2");
    }

    #[test]
    fn test_spell_find_by_rank_multiple_matches() {
        let spells = sample_spells();
        // Currently only one spell per rank in sample data
        let results = spell_find_by_rank(&spells, 3);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "RankMagic_Rank3");
    }

    #[test]
    fn test_spell_find_by_rank_no_match() {
        let spells = sample_spells();
        let results = spell_find_by_rank(&spells, 99);
        assert_eq!(results.len(), 0);
    }

    #[test]
    fn test_spell_find_by_rank_zero() {
        let spells = sample_spells();
        let results = spell_find_by_rank(&spells, 0);
        // Level-based spells should not match rank 0
        assert_eq!(results.len(), 0);
    }

    #[test]
    fn test_spell_find_multi_rank_only() {
        let spells = sample_spells();
        let results = spell_find_multi(&spells, None, None, None, Some(2), None, None);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "RankMagic_Rank2");
    }

    #[test]
    fn test_spell_find_multi_rank_and_school() {
        let spells = sample_spells();
        let results = spell_find_multi(&spells, None, Some("丙系魔法"), None, Some(3), None, None);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "RankMagic_Rank3");
    }

    #[test]
    fn test_spell_find_multi_rank_and_name() {
        let spells = sample_spells();
        let results = spell_find_multi(&spells, Some("RankMagic"), None, None, Some(2), None, None);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "RankMagic_Rank2");
    }

    #[test]
    fn test_spell_find_multi_level_and_rank_level_priority() {
        let spells = sample_spells();
        // When both level and rank are specified, level takes priority
        let results = spell_find_multi(&spells, None, None, Some(7), Some(2), None, None);
        assert_eq!(results.len(), 2); // Magic_16470 and Magic_88250 (level 7)
        // Should not include RankMagic_Rank2
    }

    #[test]
    fn test_spell_find_multi_rank_no_match() {
        let spells = sample_spells();
        let results = spell_find_multi(&spells, None, None, None, Some(99), None, None);
        assert_eq!(results.len(), 0);
    }

    #[test]
    fn test_extract_spell_rank_returns_zero_for_level_spells() {
        let spells = sample_spells();
        // Level-based spells should return 0 for rank extraction
        let level_spell = &spells[0]; // Magic_47438 (level-based)
        assert_eq!(extract_spell_rank(level_spell), 0);
    }

    #[test]
    fn test_extract_spell_level_returns_none_for_rank_spells() {
        let spells = sample_spells();
        // ランク制のスペルはレベルを持たない
        let rank_spell = &spells[5]; // RankMagic_Rank2 (rank-based)
        assert_eq!(extract_spell_level(rank_spell), None);
        assert_eq!(extract_spell_level(&spells[0]), Some(SpellLevelReq::Exact(9)));
    }

    #[test]
    fn test_value_plus_matches_level_or_above() {
        // value+ は指定のレベル以下なら一致、value は完全一致（T059）
        let json_data = r#"[
            { "name": "Magic_Plus5", "school": "MagicCat_1", "Lv": { "kind": "value+", "value+": 5 } },
            { "name": "Magic_Exact5", "school": "MagicCat_1", "Lv": { "kind": "value", "value": 5 } },
            { "name": "Magic_Rank1", "school": "MagicCat_1", "Lv": { "kind": "rank", "rank": 1 } }
        ]"#;
        let spells: Vec<Spell> = serde_json::from_str(json_data).unwrap();
        let names = |level: i32| -> Vec<String> {
            spell_find_multi(&spells, None, None, Some(level), None, None, None)
                .iter()
                .map(|s| s.name.clone())
                .collect()
        };
        assert!(names(4).is_empty());
        assert_eq!(names(5), vec!["Magic_Plus5", "Magic_Exact5"]);
        assert_eq!(names(6), vec!["Magic_Plus5"]);
        let by_level: Vec<&str> = spell_find_by_level(&spells, 6).iter().map(|s| s.name.as_str()).collect();
        assert_eq!(by_level, vec!["Magic_Plus5"]);
        assert_eq!(extract_spell_level(&spells[0]), Some(SpellLevelReq::AtMost(5)));
    }

    #[test]
    fn test_level_zero_does_not_match_rank_spells() {
        let spells = sample_spells();
        // -l 0 / lv:0 でランク制のスペルが一致しない（T058）
        assert!(spell_find_by_level(&spells, 0).is_empty());
        let results = spell_find_multi(&spells, None, None, Some(0), None, None, None);
        assert!(results.is_empty());
    }

    // ========== schoolVariant filtering tests ==========

    #[test]
    fn test_spell_find_by_school_variant_single_match() {
        let _spells = sample_spells();
        // Load real sample data which has schoolVariant field
        let json_data = r#"[
            {
                "name": "Magic_WithVariant_1",
                "school": "MagicCat_2",
                "schoolVariant": "水・氷",
                "Lv": { "kind": "value", "value": 5 },
                "MP": { "kind": "value", "value": 20 },
                "effect": "Test effect",
                "対象": { "kind": "個別", "個別": "1体" }
            },
            {
                "name": "Magic_WithVariant_2",
                "school": "MagicCat_2",
                "schoolVariant": "風",
                "Lv": { "kind": "value", "value": 3 },
                "MP": { "kind": "value", "value": 15 },
                "effect": "Test effect 2",
                "対象": { "kind": "個別", "個別": "1体" }
            }
        ]"#;
        let spells_with_variant: Vec<crate::Spell> = serde_json::from_str(json_data).unwrap();
        
        let results = spell_find_by_school_variant(&spells_with_variant, "水・氷");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "Magic_WithVariant_1");
    }

    #[test]
    fn test_spell_find_by_school_variant_multiple_matches() {
        let json_data = r#"[
            {
                "name": "Magic_Fire_1",
                "school": "MagicCat_2",
                "schoolVariant": "火",
                "Lv": { "kind": "value", "value": 3 },
                "MP": { "kind": "value", "value": 10 },
                "effect": "Test",
                "対象": { "kind": "個別", "個別": "1体" }
            },
            {
                "name": "Magic_Fire_2",
                "school": "MagicCat_2",
                "schoolVariant": "火",
                "Lv": { "kind": "value", "value": 5 },
                "MP": { "kind": "value", "value": 15 },
                "effect": "Test",
                "対象": { "kind": "個別", "個別": "1体" }
            }
        ]"#;
        let spells: Vec<crate::Spell> = serde_json::from_str(json_data).unwrap();
        
        let results = spell_find_by_school_variant(&spells, "火");
        assert_eq!(results.len(), 2);
        assert!(results.iter().all(|s| extract_school_variant(s) == Some("火")));
    }

    #[test]
    fn test_spell_find_by_school_variant_no_match() {
        let _spells = sample_spells();
        // Use empty slice for testing no match scenario
        let results = spell_find_by_school_variant(&[], "NonExistentVariant");
        assert_eq!(results.len(), 0);
    }

    // ========== god filtering tests ==========

    #[test]
    fn test_spell_find_by_god_single_match() {
        let json_data = r#"[
            {
                "name": "Divine_Spell_1",
                "school": "甲系",
                "schoolVariant": "特殊",
                "god": "Deity_A",
                "Lv": { "kind": "value", "value": 5 },
                "MP": { "kind": "value", "value": 30 },
                "effect": "Divine power",
                "対象": { "kind": "個別", "個別": "1体" }
            },
            {
                "name": "Divine_Spell_2",
                "school": "甲系",
                "schoolVariant": "特殊",
                "god": "Deity_B",
                "Lv": { "kind": "value", "value": 7 },
                "MP": { "kind": "value", "value": 40 },
                "effect": "Divine power 2",
                "対象": { "kind": "個別", "個別": "1体" }
            }
        ]"#;
        let spells: Vec<crate::Spell> = serde_json::from_str(json_data).unwrap();
        
        let results = spell_find_by_god(&spells, "Deity_A");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "Divine_Spell_1");
    }

    #[test]
    fn test_spell_find_by_god_multiple_matches() {
        let json_data = r#"[
            {
                "name": "Divine_A_1",
                "school": "甲系",
                "god": "Deity_A",
                "Lv": { "kind": "value", "value": 3 },
                "MP": { "kind": "value", "value": 20 },
                "effect": "Test",
                "対象": { "kind": "個別", "個別": "1体" }
            },
            {
                "name": "Divine_A_2",
                "school": "甲系",
                "god": "Deity_A",
                "Lv": { "kind": "value", "value": 5 },
                "MP": { "kind": "value", "value": 25 },
                "effect": "Test",
                "対象": { "kind": "個別", "個別": "1体" }
            }
        ]"#;
        let spells: Vec<crate::Spell> = serde_json::from_str(json_data).unwrap();
        
        let results = spell_find_by_god(&spells, "Deity_A");
        assert_eq!(results.len(), 2);
        assert!(results.iter().all(|s| extract_god(s) == Some("Deity_A")));
    }

    #[test]
    fn test_spell_find_by_god_no_match() {
        let _spells = sample_spells();
        // Use empty slice for testing no match scenario
        let results = spell_find_by_god(&[], "NonExistentGod");
        assert_eq!(results.len(), 0);
    }

    // ========== Combined schoolVariant/god filtering tests ==========

    #[test]
    fn test_spell_find_multi_school_variant_only() {
        let json_data = r#"[
            {
                "name": "Variant_Spell",
                "school": "MagicCat_2",
                "schoolVariant": "水・氷",
                "Lv": { "kind": "value", "value": 5 },
                "MP": { "kind": "value", "value": 20 },
                "effect": "Test",
                "対象": { "kind": "個別", "個別": "1体" }
            }
        ]"#;
        let spells: Vec<crate::Spell> = serde_json::from_str(json_data).unwrap();
        
        let results = spell_find_multi(&spells, None, None, None, None, Some("水・氷"), None);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "Variant_Spell");
    }

    #[test]
    fn test_spell_find_multi_god_only() {
        let json_data = r#"[
            {
                "name": "Divine_Test",
                "school": "甲系",
                "god": "Deity_A",
                "Lv": { "kind": "value", "value": 5 },
                "MP": { "kind": "value", "value": 30 },
                "effect": "Test",
                "対象": { "kind": "個別", "個別": "1体" }
            }
        ]"#;
        let spells: Vec<crate::Spell> = serde_json::from_str(json_data).unwrap();
        
        let results = spell_find_multi(&spells, None, None, None, None, None, Some("Deity_A"));
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "Divine_Test");
    }

    #[test]
    fn test_spell_find_multi_school_variant_and_god() {
        let json_data = r#"[
            {
                "name": "Divine_Special",
                "school": "甲系",
                "schoolVariant": "特殊",
                "god": "Deity_A",
                "Lv": { "kind": "value", "value": 7 },
                "MP": { "kind": "value", "value": 50 },
                "effect": "Special divine spell",
                "対象": { "kind": "個別", "個別": "1体" }
            },
            {
                "name": "Divine_Special_Wrong_God",
                "school": "甲系",
                "schoolVariant": "特殊",
                "god": "Deity_B",
                "Lv": { "kind": "value", "value": 7 },
                "MP": { "kind": "value", "value": 50 },
                "effect": "Another divine spell",
                "対象": { "kind": "個別", "個別": "1体" }
            }
        ]"#;
        let spells: Vec<crate::Spell> = serde_json::from_str(json_data).unwrap();
        
        let results = spell_find_multi(&spells, None, None, None, None, Some("特殊"), Some("Deity_A"));
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "Divine_Special");
    }

    #[test]
    fn test_spell_find_multi_school_variant_no_match() {
        let _spells = sample_spells();
        // Use empty slice for testing no match scenario
        let results = spell_find_multi(&[], None, None, None, None, Some("NonExistent"), None);
        assert_eq!(results.len(), 0);
    }

    #[test]
    fn test_extract_school_variant_returns_none_when_missing() {
        let spells = sample_spells();
        let spell_without_variant = &spells[0]; // Magic_47438 has no schoolVariant
        assert_eq!(extract_school_variant(spell_without_variant), None);
    }

    #[test]
    fn test_extract_god_returns_none_when_missing() {
        let spells = sample_spells();
        let spell_without_god = &spells[0]; // Magic_47438 has no god
        assert_eq!(extract_god(spell_without_god), None);
    }

    /// 拡張の素材名や効果の文字で検索しても、拡張つきのスペルは一致しない（T064）
    #[test]
    fn test_extension_text_is_not_searched() {
        let content = std::fs::read_to_string("../../data/sample/spells_sample.json")
            .expect("spells_sample.json を読み込めるべき");
        let spells: Vec<Spell> = serde_json::from_str(&content).expect("パースできるべき");
        assert!(spells.iter().any(|s| s.name == "Magic_70001" && s.extra.contains_key("拡張")));

        // 名前では一致する（検索そのものは働いている）
        let by_name = spell_find_multi(&spells, Some("Magic_70001"), None, None, None, None, None);
        assert_eq!(by_name.len(), 1);

        for text in ["Material_A", "Material_B", "ExtensionEffect_A", "ExtensionEffect_B"] {
            let found = spell_find_multi(&spells, Some(text), None, None, None, None, None);
            assert!(found.is_empty(), "「{}」で {} 件一致した", text, found.len());
        }
    }
}
