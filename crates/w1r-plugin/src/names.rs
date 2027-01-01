//! Keys for Warcraft I's own localized names and production buttons on port maps.
//! The caller supplies the full language table, including unit_* and tooltip_*.

use std::collections::BTreeMap;

/// A borrowed string, or None so that the original game can answer as usual.
pub fn lookup<'a>(w2: &str, strings: &'a BTreeMap<String, String>) -> Option<&'a str> {
    strings.get(key(w2)?).map(String::as_str).filter(|s| !s.trim().is_empty() && !s.contains('\0'))
}

/// The stand-ins follow w1_formats::pud::stand_in. Unit names have a second key at
/// stat_txt_(id + 2). The command strings instead have their own numbering.
///
/// A lookup by key alone cannot distinguish individuals. Use the trainable unit for
/// shared troop slots (e.g. 7 also represents some monsters). Leave 56 and 57 alone:
/// each represents several creatures and neither has a single trainable counterpart.
pub fn key(w2: &str) -> Option<&'static str> {
    Some(match w2 {
        "unit_0" | "stat_txt_2" => "unit_human_footman_name",
        "unit_1" | "stat_txt_3" => "unit_orc_grunt_name",
        "unit_2" | "stat_txt_4" => "unit_human_peasant_name",
        "unit_3" | "stat_txt_5" => "unit_orc_peon_name",
        "unit_4" | "stat_txt_6" => "unit_human_catapult_name",
        "unit_5" | "stat_txt_7" => "unit_orc_catapult_name",
        "unit_6" | "stat_txt_8" => "unit_human_knight_name",
        "unit_7" | "stat_txt_9" => "unit_orc_raider_name",
        "unit_8" | "stat_txt_10" => "unit_human_archer_name",
        "unit_9" | "stat_txt_11" => "unit_orc_spearman_name",
        "unit_10" | "stat_txt_12" => "unit_human_conjurer_name",
        "unit_11" | "stat_txt_13" => "unit_orc_warlock_name",
        "unit_12" | "stat_txt_14" => "unit_human_cleric_name",
        "unit_13" | "stat_txt_15" => "unit_orc_necrolyte_name",
        "unit_16" | "stat_txt_18" => "unit_other_brigand_name",
        "unit_24" | "stat_txt_26" => "unit_other_medivh_name",
        "unit_50" | "stat_txt_52" => "unit_other_lothar_name",
        "unit_55" | "stat_txt_57" => "unit_other_skeleton_name",
        "unit_58" | "stat_txt_60" | "unit_59" | "stat_txt_61" => "unit_building_farm_name",
        "unit_60" | "stat_txt_62" | "unit_61" | "stat_txt_63" => "unit_building_barracks_name",
        "unit_62" | "stat_txt_64" => "unit_building_church_name",
        "unit_63" | "stat_txt_65" => "unit_building_temple_name",
        "unit_64" | "stat_txt_66" | "unit_65" | "stat_txt_67" => "unit_building_tower_name",
        "unit_66" | "stat_txt_68" => "unit_building_stables_name",
        "unit_67" | "stat_txt_69" => "unit_building_kennel_name",
        "unit_74" | "stat_txt_76" | "unit_75" | "stat_txt_77" => "unit_building_townhall_name",
        "unit_76" | "stat_txt_78" | "unit_77" | "stat_txt_79" => "unit_building_mill_name",
        "unit_82" | "stat_txt_84" | "unit_83" | "stat_txt_85" => "unit_building_blacksmith_name",
        "unit_90" | "stat_txt_92" => "unit_building_stormwind_name",
        "unit_91" | "stat_txt_93" => "unit_building_blackrock_name",
        "unit_92" | "stat_txt_94" => "unit_building_mine_name",

        // Training commands, including the two siege engines.
        "unit_0_build" | "stat_txt_283" => "tooltip_train_footman",
        "unit_1_build" | "stat_txt_282" => "tooltip_train_grunt",
        "unit_2_build" | "stat_txt_270" => "tooltip_train_peasant",
        "unit_3_build" | "stat_txt_269" => "tooltip_train_peon",
        "unit_4_build" | "stat_txt_284" => "tooltip_train_catapult",
        "unit_5_build" | "stat_txt_285" => "tooltip_train_catapult",
        "unit_6_build" | "stat_txt_275" => "tooltip_train_knight",
        "unit_7_build" | "stat_txt_276" => "tooltip_train_raider",
        "unit_8_build" | "stat_txt_272" => "tooltip_train_archer",
        "unit_9_build" | "stat_txt_271" => "tooltip_train_spearman",
        "unit_10_build" | "stat_txt_281" => "tooltip_train_conjurer",
        "unit_11_build" | "stat_txt_279" => "tooltip_train_warlock",
        "unit_12_build" | "stat_txt_277" => "tooltip_train_cleric",
        "unit_13_build" | "stat_txt_278" => "tooltip_train_necrolyte",

        // Construction commands. The two keeps and the mine have no matching command.
        "unit_58_build" | "unit_59_build" | "stat_txt_306" => "tooltip_build_farm",
        "unit_60_build" | "unit_61_build" | "stat_txt_299" => "tooltip_build_barracks",
        "unit_62_build" | "stat_txt_304" => "tooltip_build_church",
        "unit_63_build" | "stat_txt_305" => "tooltip_build_temple",
        "unit_64_build" | "unit_65_build" | "stat_txt_303" => "tooltip_build_tower",
        "unit_66_build" | "stat_txt_301" => "tooltip_build_stable",
        "unit_67_build" | "stat_txt_302" => "tooltip_build_kennel",
        "unit_74_build" | "unit_75_build" | "stat_txt_307" | "stat_txt_308" => "tooltip_build_townhall",
        "unit_76_build" | "unit_77_build" | "stat_txt_300" => "tooltip_build_mill",
        "unit_82_build" | "unit_83_build" | "stat_txt_314" => "tooltip_build_blacksmith",
        "unit_103_build" | "unit_104_build" | "stat_txt_312" => "tooltip_build_wall",
        "stat_txt_398" => "tooltip_build_basic",
        "stat_txt_399" => "tooltip_build_advanced",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_key_families_agree_for_all_converted_slots() {
        for kind in 0..=50 {
            let Some((id, _, _)) = w1_formats::pud::stand_in(kind) else { continue };
            let name = key(&format!("unit_{id}"));
            assert_eq!(name.is_some(), !matches!(id, 56 | 57), "slot {id}");
            assert_eq!(name, key(&format!("stat_txt_{}", id + 2)), "slot {id}");
        }
    }

    #[test]
    fn training_and_construction_use_their_own_numbers() {
        let strings = BTreeMap::from([
            ("unit_orc_raider_name".into(), "Scout".into()),
            ("tooltip_train_raider".into(), "Recruit scout".into()),
            ("tooltip_build_stable".into(), "Raise a shed".into()),
            ("tooltip_build_townhall".into(), "Raise a lodge".into()),
        ]);
        for (keys, expected) in [
            (&["unit_7", "stat_txt_9"][..], "Scout"),
            (&["unit_7_build", "stat_txt_276"], "Recruit scout"),
            (&["unit_66_build", "stat_txt_301"], "Raise a shed"),
            (&["unit_74_build", "unit_75_build", "stat_txt_307", "stat_txt_308"], "Raise a lodge"),
        ] {
            for k in keys {
                assert_eq!(lookup(k, &strings), Some(expected), "{k}");
            }
        }
    }

    #[test]
    fn unsupported_or_missing_translations_pass_through() {
        let strings = BTreeMap::from([("unit_building_farm_name".into(), "  ".into()), ("unit_human_archer_name".into(), "bad\0text".into())]);
        for k in ["unit_0", "unit_58", "unit_8", "unit_7_requirement", "unit_07", "unit_57", "unit_90_build", "stat_txt_315", "campaign"] {
            assert_eq!(lookup(k, &strings), None, "{k}");
        }
    }
}
