#![feature(
    concat_idents,
    proc_macro_hygiene
)]
#![allow(
    unused_imports,
    non_upper_case_globals,
    non_snake_case,
    clippy::borrow_interior_mutable_const
)]

use {
    smash::{
        lua2cpp::*,
        phx::*,
        app::{sv_animcmd::*, lua_bind::*, *},
        lib::{lua_const::*, L2CValue, L2CAgent},
        hash40
    },
    smash_script::*,
    smashline::{*, Priority::*}
};
use table_const::*;
use dionysus_api::v2::{fighter, Manifest};
pub use variables::*;

fighter!(HILDA, "hilda");
pub const COSTUMES: u8 = 8;

pub fn shortaxe_article_id() -> Option<i32> { HILDA.article("shortaxe").index() }
pub const FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_SUMMON_SHORTAXE : i32 = 0x200000E3;
pub const FIGHTER_IKE_INSTANCE_WORK_ID_INT_SMASH_CHARGE_FRAME : i32 = 0x100000C1;
pub const FIGHTER_IKE_INSTANCE_WORK_ID_FLOAT_ATTACK4_ARMOR_DAMAGE_START : i32 = 0x4C;
pub const FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_ATTACK4_CRIT_ZOOM : i32 = 0x200000E4;
pub const FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_SHORTAXE_HELD : i32 = 0x200000E5;
pub const FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_SWORD_HIDDEN_GUARD : i32 = 0x200000E6;
pub const FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_AXE_GLOW_HIT_SEEN : i32 = 0x200000E7;
pub const FIGHTER_IKE_INSTANCE_WORK_ID_INT_AXE_GLOW_HOLD : i32 = 0x100000C2;
pub const FIGHTER_IKE_INSTANCE_WORK_ID_INT_LIGHTNING_AIM : i32 = 0x100000C3;
pub const FIGHTER_IKE_INSTANCE_WORK_ID_INT_LIGHTNING_ARROW : i32 = 0x100000C4;
pub const FIGHTER_IKE_INSTANCE_WORK_ID_INT_LIGHTNING_PULL_FX : i32 = 0x100000C5;
pub const FIGHTER_IKE_INSTANCE_WORK_ID_INT_LIGHTNING_RUSH_FRAMES : i32 = 0x100000C7;
pub const FIGHTER_IKE_INSTANCE_WORK_ID_INT_LIGHTNING_CHARGE_PCT : i32 = 0x100000C8;
pub const FIGHTER_IKE_INSTANCE_WORK_ID_INT_SHORTAXE_ID : i32 = 0x100000C0;
pub const WEAPON_IKE_SHORTAXE_INSTANCE_WORK_ID_FLAG_PLANTED : i32 = 0x20000008;
pub const WEAPON_IKE_SHORTAXE_INSTANCE_WORK_ID_FLOAT_GRAVITY : i32 = 0x3;

pub fn check_deps() -> bool {
    let mut passed = true;

    for dep in [
        "rom:/skyline/plugins/libparam_config.nro",
        "rom:/skyline/plugins/libthe_csk_collection.nro",
        "rom:/skyline/plugins/libarcropolis.nro",
        "rom:/skyline/plugins/libnro_hook.nro",
        "rom:/skyline/plugins/libsmashline_plugin.nro",
        "rom:/skyline/plugins/libssbu_dionysus.nro",
    ] {
        if !std::path::Path::new(dep).is_file() {
            println!("{} not found! This installation is incomplete. Please download all dependencies listed in the README file.", dep);
            passed = false;
        }
    }

    passed
}

extern "C" fn mods_mounted() {
    let Some(kind) = HILDA.kind().get() else {
        return;
    };

    param_config::disable_kirby_copy(kind, vec![-1]);
    if let Some(shortaxe) = HILDA.article("shortaxe").weapon_kind() {
        param_config::disable_villager_pocket(kind, vec![-1], shortaxe);
    }
    for (name, value) in [
        ("walk_accel_mul", PARAM_WALK_ACCEL_MUL),
        ("walk_accel_add", PARAM_WALK_ACCEL_ADD),
        ("walk_speed_max", PARAM_WALK_SPEED_MAX),
        ("ground_brake", PARAM_GROUND_BRAKE),
        ("run_accel_mul", PARAM_RUN_ACCEL_MUL),
        ("run_accel_add", PARAM_RUN_ACCEL_ADD),
        ("run_speed_max", PARAM_RUN_SPEED_MAX),
        ("dash_speed", PARAM_DASH_SPEED),
        ("jump_initial_y", PARAM_JUMP_INITIAL_Y),
        ("jump_y", PARAM_JUMP_Y),
        ("mini_jump_y", PARAM_MINI_JUMP_Y),
        ("jump_aerial_y", PARAM_JUMP_AERIAL_Y),
        ("jump_speed_x_mul", PARAM_JUMP_SPEED_X_MUL),
        ("jump_speed_x_max", PARAM_JUMP_SPEED_X_MAX),
        ("landing_attack_air_frame_n", PARAM_LANDING_ATTACK_AIR_FRAME_N),
        ("landing_attack_air_frame_f", PARAM_LANDING_ATTACK_AIR_FRAME_F),
        ("landing_attack_air_frame_b", PARAM_LANDING_ATTACK_AIR_FRAME_B),
        ("landing_attack_air_frame_hi", PARAM_LANDING_ATTACK_AIR_FRAME_HI),
        ("landing_attack_air_frame_lw", PARAM_LANDING_ATTACK_AIR_FRAME_LW),
        ("weight", PARAM_WEIGHT),
    ] {
        if !HILDA.param(name).set(value as f64) {
            println!("[hilda_moveset] param {} refused", name);
        }
    }

    if !the_csk_collection_api::add_narration_characall_entry("vc_narration_characall_hilda") {
        println!("[hilda_moveset] Failed to register vc_narration_characall_hilda!");
    }
    the_csk_collection_api::add_chara_db_entry_info(the_csk_collection_api::CharacterDatabaseEntry {
        ui_chara_id: smash::hash40("ui_chara_hilda"), 
        clone_from_ui_chara_id: Some(0xC629A3E1A /* ui_chara_ike */),
        fighter_kind: the_csk_collection_api::Hash40Type::Overwrite(smash::hash40("fighter_kind_hilda")), 
        fighter_kind_corps: the_csk_collection_api::Hash40Type::Overwrite(smash::hash40("fighter_kind_hilda")), 
        ui_series_id: the_csk_collection_api::Hash40Type::Overwrite(0x14B618467B /* ui_series_fireemblem */), 
        fighter_type: the_csk_collection_api::Hash40Type::Overwrite(0x1353795179 /* fighter_type_normal */), 
        alt_chara_id: the_csk_collection_api::Hash40Type::Overwrite(0x0), 
        shop_item_tag: the_csk_collection_api::Hash40Type::Overwrite(0x0), 
        name_id: the_csk_collection_api::StringType::Overwrite(the_csk_collection_api::CStrCSK::new("hilda")), 
        exhibit_year: the_csk_collection_api::ShortType::Overwrite(2019), 
        exhibit_day_order: the_csk_collection_api::IntType::Overwrite(42001), 
        extra_flags: the_csk_collection_api::IntType::Overwrite(0), 
        ext_skill_page_num: the_csk_collection_api::SignedByteType::Overwrite(1), 
        skill_list_order: the_csk_collection_api::SignedByteType::Optional(Some(83)), 
        disp_order: the_csk_collection_api::SignedByteType::Optional(Some(83)), 
        save_no: the_csk_collection_api::SignedByteType::Overwrite(36), 
        chara_count: the_csk_collection_api::SignedByteType::Overwrite(1), 
        is_img_ext_skill_page0: the_csk_collection_api::BoolType::Overwrite(true), 
        is_img_ext_skill_page1: the_csk_collection_api::BoolType::Overwrite(false), 
        is_img_ext_skill_page2: the_csk_collection_api::BoolType::Overwrite(false), 
        can_select: the_csk_collection_api::BoolType::Overwrite(true), 
        is_usable_soundtest: the_csk_collection_api::BoolType::Overwrite(true), 
        is_called_pokemon: the_csk_collection_api::BoolType::Overwrite(false), 
        is_mii: the_csk_collection_api::BoolType::Overwrite(false), 
        is_boss: the_csk_collection_api::BoolType::Overwrite(false), 
        is_hidden_boss: the_csk_collection_api::BoolType::Overwrite(false), 
        is_dlc: the_csk_collection_api::BoolType::Overwrite(false), 
        is_patch: the_csk_collection_api::BoolType::Overwrite(false), 
        is_plural_message: the_csk_collection_api::BoolType::Overwrite(false), 
        is_plural_narration: the_csk_collection_api::BoolType::Overwrite(false), 
        is_article: the_csk_collection_api::BoolType::Overwrite(false), 
        has_multiple_face: the_csk_collection_api::BoolType::Overwrite(false), 
        result_pf0: the_csk_collection_api::BoolType::Overwrite(true), 
        result_pf1: the_csk_collection_api::BoolType::Overwrite(true), 
        result_pf2: the_csk_collection_api::BoolType::Overwrite(true), 
        color_num: the_csk_collection_api::UnsignedByteType::Overwrite(COSTUMES), 
        extra_hash_maps: the_csk_collection_api::Hash40Map::Overwrite(std::collections::HashMap::from([
                (0x1337FC912E /* characall_label_c00 */, the_csk_collection_api::Hash40Type::Overwrite(smash::hash40("vc_narration_characall_hilda"))), 
                (0x1340FBA1B8 /* characall_label_c01 */, the_csk_collection_api::Hash40Type::Overwrite(0x0)), 
                (0x13D9F2F002 /* characall_label_c02 */, the_csk_collection_api::Hash40Type::Overwrite(0x0)), 
                (0x13AEF5C094 /* characall_label_c03 */, the_csk_collection_api::Hash40Type::Overwrite(0x0)), 
                (0x1330915537 /* characall_label_c04 */, the_csk_collection_api::Hash40Type::Overwrite(0x0)), 
                (0x13479665A1 /* characall_label_c05 */, the_csk_collection_api::Hash40Type::Overwrite(0x0)), 
                (0x13DE9F341B /* characall_label_c06 */, the_csk_collection_api::Hash40Type::Overwrite(0x0)), 
                (0x13A998048D /* characall_label_c07 */, the_csk_collection_api::Hash40Type::Overwrite(0x0)), 
                (0x1B8B13E500 /* characall_label_article_c00 */, the_csk_collection_api::Hash40Type::Overwrite(0x0)), 
                (0x1BFC14D596 /* characall_label_article_c01 */, the_csk_collection_api::Hash40Type::Overwrite(0x0)), 
                (0x1B651D842C /* characall_label_article_c02 */, the_csk_collection_api::Hash40Type::Overwrite(0x0)), 
                (0x1B121AB4BA /* characall_label_article_c03 */, the_csk_collection_api::Hash40Type::Overwrite(0x0)), 
                (0x1B8C7E2119 /* characall_label_article_c04 */, the_csk_collection_api::Hash40Type::Overwrite(0x0)), 
                (0x1BFB79118F /* characall_label_article_c05 */, the_csk_collection_api::Hash40Type::Overwrite(0x0)), 
                (0x1B62704035 /* characall_label_article_c06 */, the_csk_collection_api::Hash40Type::Overwrite(0x0)), 
                (0x1B157770A3 /* characall_label_article_c07 */, the_csk_collection_api::Hash40Type::Overwrite(0x0)), 
                (0x160ab9eb98 /* original_ui_chara_hash */, the_csk_collection_api::Hash40Type::Overwrite(0xC629A3E1A /* ui_chara_ike */)),
        ])), 
        extra_index_maps: the_csk_collection_api::UnsignedByteMap::Overwrite(std::collections::HashMap::from([
                (0x915C075DE /* c00_index */, the_csk_collection_api::UnsignedByteType::Overwrite(0)), 
                (0x9B3B77E6A /* c01_index */, the_csk_collection_api::UnsignedByteType::Overwrite(0)), 
                (0x9825F64F7 /* c02_index */, the_csk_collection_api::UnsignedByteType::Overwrite(0)), 
                (0x924286F43 /* c03_index */, the_csk_collection_api::UnsignedByteType::Overwrite(0)), 
                (0x9E18F51CD /* c04_index */, the_csk_collection_api::UnsignedByteType::Overwrite(0)), 
                (0x947F85A79 /* c05_index */, the_csk_collection_api::UnsignedByteType::Overwrite(0)), 
                (0x9761040E4 /* c06_index */, the_csk_collection_api::UnsignedByteType::Overwrite(0)), 
                (0x9D0674B50 /* c07_index */, the_csk_collection_api::UnsignedByteType::Overwrite(0)), 
                (0x9E48F9289 /* n00_index */, the_csk_collection_api::UnsignedByteType::Overwrite(0)), 
                (0x942F8993D /* n01_index */, the_csk_collection_api::UnsignedByteType::Overwrite(0)), 
                (0x9731083A0 /* n02_index */, the_csk_collection_api::UnsignedByteType::Overwrite(0)), 
                (0x9D5678814 /* n03_index */, the_csk_collection_api::UnsignedByteType::Overwrite(0)), 
                (0x910C0B69A /* n04_index */, the_csk_collection_api::UnsignedByteType::Overwrite(0)), 
                (0x9B6B7BD2E /* n05_index */, the_csk_collection_api::UnsignedByteType::Overwrite(0)), 
                (0x9875FA7B3 /* n06_index */, the_csk_collection_api::UnsignedByteType::Overwrite(0)), 
                (0x92128AC07 /* n07_index */, the_csk_collection_api::UnsignedByteType::Overwrite(0)), 
                (0x9F873561A /* c00_group */, the_csk_collection_api::UnsignedByteType::Overwrite(0)), 
                (0x95E045DAE /* c01_group */, the_csk_collection_api::UnsignedByteType::Overwrite(0)), 
                (0x96FEC4733 /* c02_group */, the_csk_collection_api::UnsignedByteType::Overwrite(0)), 
                (0x9C99B4C87 /* c03_group */, the_csk_collection_api::UnsignedByteType::Overwrite(0)), 
                (0x90C3C7209 /* c04_group */, the_csk_collection_api::UnsignedByteType::Overwrite(0)), 
                (0x9AA4B79BD /* c05_group */, the_csk_collection_api::UnsignedByteType::Overwrite(0)), 
                (0x99BA36320 /* c06_group */, the_csk_collection_api::UnsignedByteType::Overwrite(0)), 
                (0x93DD46894 /* c07_group */, the_csk_collection_api::UnsignedByteType::Overwrite(0)), 
                (0x11895f00fc /* color_start_index */, the_csk_collection_api::UnsignedByteType::Overwrite(0)),
        ])), 
        ..std::default::Default::default()
    });

    the_csk_collection_api::set_fighter_jingle(smash::hash40("ui_chara_hilda"), "zz02_f_master");

    the_csk_collection_api::add_chara_layout_db_entry_info(the_csk_collection_api::CharacterLayoutDatabaseEntry {
        ui_layout_id: smash::hash40("ui_chara_hilda_00"), 
        ui_chara_id: the_csk_collection_api::Hash40Type::Overwrite(smash::hash40("ui_chara_hilda")),
        chara_color: the_csk_collection_api::UnsignedByteType::Optional(Some(0)), 
        eye_0_flash_count: the_csk_collection_api::UnsignedByteType::Optional(Some(2)), 
        eye_1_flash_count: the_csk_collection_api::UnsignedByteType::Optional(Some(2)), 
        eye_2_flash_count: the_csk_collection_api::UnsignedByteType::Optional(Some(2)), 
        eye_0_flash0_pos_x: the_csk_collection_api::FloatType::Optional(Some(-57.0)), 
        eye_0_flash0_pos_y: the_csk_collection_api::FloatType::Optional(Some(213.0)), 
        eye_0_flash1_pos_x: the_csk_collection_api::FloatType::Optional(Some(80.0)), 
        eye_0_flash1_pos_y: the_csk_collection_api::FloatType::Optional(Some(207.0)), 
        eye_0_flash2_pos_x: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        eye_0_flash2_pos_y: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        eye_0_flash3_pos_x: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        eye_0_flash3_pos_y: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        eye_0_flash4_pos_x: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        eye_0_flash4_pos_y: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        eye_1_flash0_pos_x: the_csk_collection_api::FloatType::Optional(Some(-52.0)), 
        eye_1_flash0_pos_y: the_csk_collection_api::FloatType::Optional(Some(194.0)), 
        eye_1_flash1_pos_x: the_csk_collection_api::FloatType::Optional(Some(78.0)), 
        eye_1_flash1_pos_y: the_csk_collection_api::FloatType::Optional(Some(188.0)), 
        eye_1_flash2_pos_x: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        eye_1_flash2_pos_y: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        eye_1_flash3_pos_x: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        eye_1_flash3_pos_y: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        eye_1_flash4_pos_x: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        eye_1_flash4_pos_y: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        eye_2_flash0_pos_x: the_csk_collection_api::FloatType::Optional(Some(-44.0)), 
        eye_2_flash0_pos_y: the_csk_collection_api::FloatType::Optional(Some(96.0)), 
        eye_2_flash1_pos_x: the_csk_collection_api::FloatType::Optional(Some(59.0)), 
        eye_2_flash1_pos_y: the_csk_collection_api::FloatType::Optional(Some(91.0)), 
        eye_2_flash2_pos_x: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        eye_2_flash2_pos_y: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        eye_2_flash3_pos_x: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        eye_2_flash3_pos_y: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        eye_2_flash4_pos_x: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        eye_2_flash4_pos_y: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        eye_flash_info_pos_x: the_csk_collection_api::FloatType::Optional(Some(18.0)), 
        eye_flash_info_pos_y: the_csk_collection_api::FloatType::Optional(Some(-7.0)), 
        chara_1_offset_x: the_csk_collection_api::FloatType::Optional(Some(-6.0)), 
        chara_1_offset_y: the_csk_collection_api::FloatType::Optional(Some(-50.0)), 
        chara_1_scale: the_csk_collection_api::FloatType::Optional(Some(1.09)), 
        chara_1_1_offset_x: the_csk_collection_api::FloatType::Optional(Some(-2.0)), 
        chara_1_1_offset_y: the_csk_collection_api::FloatType::Optional(Some(-54.0)), 
        chara_1_1_scale: the_csk_collection_api::FloatType::Optional(Some(1.54)), 
        chara_1_2_offset_x: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        chara_1_2_offset_y: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        chara_1_2_scale: the_csk_collection_api::FloatType::Optional(Some(1.0)), 
        chara_1_3_offset_x: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        chara_1_3_offset_y: the_csk_collection_api::FloatType::Optional(Some(-38.0)), 
        chara_1_3_scale: the_csk_collection_api::FloatType::Optional(Some(1.5)), 
        chara_1_4_offset_x: the_csk_collection_api::FloatType::Optional(Some(-2.0)), 
        chara_1_4_offset_y: the_csk_collection_api::FloatType::Optional(Some(-36.0)), 
        chara_1_4_scale: the_csk_collection_api::FloatType::Optional(Some(1.54)), 
        chara_1_5_offset_x: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        chara_1_5_offset_y: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        chara_1_5_scale: the_csk_collection_api::FloatType::Optional(Some(1.0)), 
        chara_3_0_offset_x: the_csk_collection_api::FloatType::Optional(Some(-268.0)), 
        chara_3_0_offset_y: the_csk_collection_api::FloatType::Optional(Some(-181.0)), 
        chara_3_0_scale: the_csk_collection_api::FloatType::Optional(Some(1.0)), 
        chara_3_1_offset_x: the_csk_collection_api::FloatType::Optional(Some(-226.0)), 
        chara_3_1_offset_y: the_csk_collection_api::FloatType::Optional(Some(-181.0)), 
        chara_3_1_scale: the_csk_collection_api::FloatType::Optional(Some(0.95)), 
        chara_3_2_offset_x: the_csk_collection_api::FloatType::Optional(Some(-220.0)), 
        chara_3_2_offset_y: the_csk_collection_api::FloatType::Optional(Some(-100.0)), 
        chara_3_2_scale: the_csk_collection_api::FloatType::Optional(Some(0.8)), 
        chara_3_3_offset_x: the_csk_collection_api::FloatType::Optional(Some(-238.0)), 
        chara_3_3_offset_y: the_csk_collection_api::FloatType::Optional(Some(-181.0)), 
        chara_3_3_scale: the_csk_collection_api::FloatType::Optional(Some(1.0)), 
        chara_3_4_offset_x: the_csk_collection_api::FloatType::Optional(Some(-238.0)), 
        chara_3_4_offset_y: the_csk_collection_api::FloatType::Optional(Some(-181.0)), 
        chara_3_4_scale: the_csk_collection_api::FloatType::Optional(Some(1.0)), 
        chara_3_5_offset_x: the_csk_collection_api::FloatType::Optional(Some(-224.0)), 
        chara_3_5_offset_y: the_csk_collection_api::FloatType::Optional(Some(-215.0)), 
        chara_3_5_scale: the_csk_collection_api::FloatType::Optional(Some(1.02)), 
        chara_3_6_offset_x: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        chara_3_6_offset_y: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        chara_3_6_scale: the_csk_collection_api::FloatType::Optional(Some(1.0)), 
        chara_3_7_offset_x: the_csk_collection_api::FloatType::Optional(Some(-238.0)), 
        chara_3_7_offset_y: the_csk_collection_api::FloatType::Optional(Some(-181.0)), 
        chara_3_7_scale: the_csk_collection_api::FloatType::Optional(Some(1.0)), 
        chara_5_offset_x: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        chara_5_offset_y: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        chara_5_scale: the_csk_collection_api::FloatType::Optional(Some(1.0)), 
        chara_select_icon_list_offset_x: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        chara_select_icon_list_offset_y: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        chara_select_icon_list_scale: the_csk_collection_api::FloatType::Optional(Some(1.0)), 
        chara_7_0_offset_x: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        chara_7_0_offset_y: the_csk_collection_api::FloatType::Optional(Some(3.0)), 
        chara_7_0_scale: the_csk_collection_api::FloatType::Optional(Some(0.92)), 
        chara_7_1_offset_x: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        chara_7_1_offset_y: the_csk_collection_api::FloatType::Optional(Some(3.0)), 
        chara_7_1_scale: the_csk_collection_api::FloatType::Optional(Some(0.92)), 
        chara_0_offset_x: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        chara_0_offset_y: the_csk_collection_api::FloatType::Optional(Some(0.0)), 
        chara_0_scale: the_csk_collection_api::FloatType::Optional(Some(1.0)), 
        spirits_eye_visible: the_csk_collection_api::BoolType::Optional(Some(true)), 
        ..std::default::Default::default()
    });

    tips::add_tips();

    aerials::install();
    grounded::install();
    smashes::install();
    special::install();
    frame::install();
    finalsmash::install();
}

mod aerials;
mod grounded;
mod smashes;
mod special;
mod frame;
mod finalsmash;
mod hooks;
mod variables;
mod tips;

#[skyline::main(name = "hilda_moveset")]
pub fn main() {
    if !check_deps() {
        return;
    }

    let manifest = Manifest::new("hilda", "ike")
        .costumes(COSTUMES as u32)
        .own_css()
        .staffroll()
        .article("shortaxe", "koopajr/cannonball")
        .article_original_code("shortaxe", false);
    if let Err(error) = HILDA.register(manifest) {
        println!("[hilda_moveset] Dionysus registration refused: {:?}", error);
        return;
    }

    hooks::install();

    if let Err(error) = dionysus_api::v2::on_mods_mounted(mods_mounted) {
        println!("[hilda_moveset] mount event unavailable ({:?}), installing now", error);
        mods_mounted();
    }
}