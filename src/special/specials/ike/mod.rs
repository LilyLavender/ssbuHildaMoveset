use super::*;

// STATUS
unsafe extern "C" fn ike_specials_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    StatusModule::init_settings(
        fighter.module_accessor, 
        smash::app::SituationKind(*SITUATION_KIND_NONE),  
        *FIGHTER_KINETIC_TYPE_UNIQ,
        GROUND_CORRECT_KIND_KEEP.into(), 
        smash::app::GroundCliffCheckKind(*GROUND_CLIFF_CHECK_KIND_NONE), 
        true, 
        FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_FLAG.into(), 
        *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_INT, 
        FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_FLOAT.into(), 
        0
    );
    FighterStatusModuleImpl::set_fighter_status_data(
        fighter.module_accessor, 
        false, 
        *FIGHTER_TREADED_KIND_NO_REAC, 
        false, 
        false, 
        false, 
        (*FIGHTER_LOG_MASK_FLAG_ATTACK_KIND_SPECIAL_S | *FIGHTER_LOG_MASK_FLAG_ACTION_CATEGORY_ATTACK | *FIGHTER_LOG_MASK_FLAG_ACTION_TRIGGER_ON | *FIGHTER_LOG_MASK_FLAG_SHOOT) as u64, 
        FIGHTER_STATUS_ATTR_START_TURN.into(), 
        FIGHTER_POWER_UP_ATTACK_BIT_SPECIAL_S.into(), 
        0
    );
    0.into()
}

unsafe extern "C" fn ike_specials_exit(_fighter: &mut L2CFighterCommon) -> L2CValue {
    return 0.into();
}

unsafe extern "C" fn ike_specials_exec(fighter: &mut L2CFighterCommon) -> L2CValue {
    let situation_kind = StatusModule::situation_kind(fighter.module_accessor);
    if situation_kind == *SITUATION_KIND_AIR {
        KineticModule::enable_energy(fighter.module_accessor, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
        let air_accel_y = WorkModule::get_param_float(fighter.module_accessor, hash40("air_accel_y"), 0) * -1.0;
        let air_speed_y_stable = WorkModule::get_param_float(fighter.module_accessor, hash40("air_speed_y_stable"), 0);
        sv_kinetic_energy!(set_accel, fighter, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY, air_accel_y);
        sv_kinetic_energy!(set_limit_speed, fighter, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY, air_speed_y_stable);
    }
    return 0.into();
}

unsafe extern "C" fn ike_specials_init(_fighter: &mut L2CFighterCommon) -> L2CValue {
    return 0.into();
}

unsafe extern "C" fn ike_specials_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    // Summon axe if one doesn't exist
    if !shortaxe::ike_shortaxe_is_exist(fighter.module_accessor) {
        WorkModule::on_flag(fighter.module_accessor, FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_SUMMON_SHORTAXE);
    }
    PostureModule::set_stick_lr(fighter.module_accessor, 0.0);
    PostureModule::update_rot_y_lr(fighter.module_accessor);
    fighter.sub_shift_status_main(L2CValue::Ptr(ike_specials_main_loop as *const () as _))
}

unsafe extern "C" fn ike_specials_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    if fighter.sub_wait_ground_check_common(false.into()).get_bool()
    || fighter.sub_air_check_fall_common().get_bool() {
        return 1.into();
    }

    let is_end = MotionModule::is_end(fighter.module_accessor);
    if is_end {
        if fighter.global_table[SITUATION_KIND] == *SITUATION_KIND_GROUND {
            fighter.change_status(FIGHTER_STATUS_KIND_WAIT.into(), false.into());
        } else {
            fighter.change_status(FIGHTER_STATUS_KIND_FALL.into(), false.into());
        }
    }
    
    let is_changing = StatusModule::is_changing(fighter.module_accessor);
    if is_changing || fighter.global_table[PREV_SITUATION_KIND].get_i32() != fighter.global_table[SITUATION_KIND].get_i32() {
        if fighter.global_table[SITUATION_KIND] == *SITUATION_KIND_GROUND {
            KineticModule::change_kinetic(fighter.module_accessor, *FIGHTER_KINETIC_TYPE_GROUND_STOP);
            GroundModule::correct(fighter.module_accessor, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP_ATTACK));
            fighter.sub_fighter_cliff_check(GROUND_CLIFF_CHECK_KIND_NONE.into());
            let status_frame = fighter.global_table[STATUS_FRAME].get_f32();
            if status_frame == 0.0 {
                MotionModule::change_motion(fighter.module_accessor, Hash40::new("special_s"), 0.0, 1.0, false, 0.0, false, false);
            } else if MotionModule::frame(fighter.module_accessor) > SPECIAL_S_LANDING_CUTOFF_FRAME {
                fighter.change_status(FIGHTER_STATUS_KIND_LANDING.into(), false.into());
                return 1.into();
            } else {
                MotionModule::change_motion_inherit_frame(fighter.module_accessor, Hash40::new("special_s"), -1.0, 1.0, 0.0, false, false);
            }
        } else {
            GroundModule::correct(fighter.module_accessor, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
            fighter.sub_fighter_cliff_check(GROUND_CLIFF_CHECK_KIND_ON_DROP_BOTH_SIDES.into());
            let status_frame = fighter.global_table[STATUS_FRAME].get_f32();
            if status_frame == 0.0 {
                MotionModule::change_motion(fighter.module_accessor, Hash40::new("special_air_s"), 0.0, 1.0, false, 0.0, false, false);
            } else {
                MotionModule::change_motion_inherit_frame(fighter.module_accessor, Hash40::new("special_air_s"), -1.0, 1.0, 0.0, false, false);
            }
        }
    }

    if fighter.sub_transition_group_check_air_cliff().get_bool() {
        return 1.into();
    }

    return 0.into();
}

unsafe extern "C" fn ike_specials_end(fighter: &mut L2CFighterCommon) -> L2CValue {
    WorkModule::off_flag(fighter.module_accessor, FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_SUMMON_SHORTAXE);
    if WorkModule::is_flag(fighter.module_accessor, FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_SHORTAXE_HELD) {
        WorkModule::off_flag(fighter.module_accessor, FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_SHORTAXE_HELD);
        if let Some(shortaxe) = shortaxe_article_id() {
            ArticleModule::remove_exist(fighter.module_accessor, shortaxe, smash::app::ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL));
        }
    }
    VisibilityModule::set_int64(fighter.module_accessor, hash40("sword"), hash40("sword_normal"));
    return 0.into();
}

// ACMD
unsafe extern "C" fn ike_game_specials(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if macros::is_excute(agent) {
        VisibilityModule::set_int64(agent.module_accessor, hash40("sword"), hash40("sword_hide"));
        if WorkModule::is_flag(agent.module_accessor, FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_SUMMON_SHORTAXE) {
            if let Some(shortaxe) = shortaxe_article_id() {
                ArticleModule::generate_article(agent.module_accessor, shortaxe, false, -1);
            }
            WorkModule::on_flag(agent.module_accessor, FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_SHORTAXE_HELD);
        }
    }
    frame(agent.lua_state_agent, 18.0);
    if macros::is_excute(agent) {
        if WorkModule::is_flag(agent.module_accessor, FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_SHORTAXE_HELD) {
            WorkModule::off_flag(agent.module_accessor, FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_SHORTAXE_HELD);
            if let Some(shortaxe) = shortaxe_article_id() {
                ArticleModule::change_status(agent.module_accessor, shortaxe, shortaxe::SHORTAXE_STATUS_KIND_FLY, smash::app::ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL));
            }
        }
    }
}

unsafe extern "C" fn ike_effect_specials(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 18.0);
    if macros::is_excute(agent) {
        if !WorkModule::is_flag(agent.module_accessor, FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_SUMMON_SHORTAXE) {
            macros::EFFECT(agent, Hash40::new("sys_misfire"), Hash40::new("top"), 12, 10, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
        }
    }
}

unsafe extern "C" fn ike_sound_specials(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 12.0);
    if macros::is_excute(agent) {
        macros::PLAY_SEQUENCE(agent, Hash40::new("seq_ike_rnd_attack"));
    }
    frame(agent.lua_state_agent, 16.0);
    if macros::is_excute(agent) {
        if WorkModule::is_flag(agent.module_accessor, FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_SUMMON_SHORTAXE) {
            macros::PLAY_SE(agent, Hash40::new("se_ike_swing_l"));
        }
    }
    frame(agent.lua_state_agent, 18.0);
    if macros::is_excute(agent) {
        if WorkModule::is_flag(agent.module_accessor, FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_SUMMON_SHORTAXE) {
            macros::PLAY_SE(agent, Hash40::new("se_common_throw_02"));
        } else {
            macros::PLAY_SE(agent, Hash40::new("se_common_swing_01"));
        }
    }
}

unsafe extern "C" fn ike_expression_specials(_agent: &mut L2CAgentBase) {}

pub fn install() {
    Agent::new("hilda")
        .status(Pre, *FIGHTER_STATUS_KIND_SPECIAL_S, ike_specials_pre)
        .status(Exit, *FIGHTER_STATUS_KIND_SPECIAL_S, ike_specials_exit)
        .status(Exec, *FIGHTER_STATUS_KIND_SPECIAL_S, ike_specials_exec)
        .status(Init, *FIGHTER_STATUS_KIND_SPECIAL_S, ike_specials_init)
        .status(Main, *FIGHTER_STATUS_KIND_SPECIAL_S, ike_specials_main)
        .status(End, *FIGHTER_STATUS_KIND_SPECIAL_S, ike_specials_end)
        .game_acmd("game_specials", ike_game_specials, Default)
        .game_acmd("game_specialairs", ike_game_specials, Default)
        .effect_acmd("effect_specials", ike_effect_specials, Default)
        .effect_acmd("effect_specialairs", ike_effect_specials, Default)
        .sound_acmd("sound_specials", ike_sound_specials, Default)
        .sound_acmd("sound_specialairs", ike_sound_specials, Default)
        .expression_acmd("expression_specials", ike_expression_specials, Default)
        .expression_acmd("expression_specialairs", ike_expression_specials, Default)
        .install();
}

