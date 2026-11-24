use super::*;

// HELPERS
// fixes an annoying crash
#[repr(C, align(16))]
struct RayOut {
    v: Vector2f,
    _pad: [f32; 2],
}

// Distance of given shockwave step
fn ike_final_wave_z(step: i32) -> f32 {
    24.0 + 66.0 * step as f32 / 13.0
}

// Height of the floor under given x
unsafe fn ike_final_floor(boma: *mut BattleObjectModuleAccessor, x: f32, y: f32, drop: f32) -> Option<f32> {
    let start = Vector2f { x, y: y + FINAL_WAVE_STEP_HEIGHT };
    let ray = Vector2f { x: 0.0, y: -(FINAL_WAVE_STEP_HEIGHT + drop) };
    let mut out = RayOut { v: Vector2f { x: 0.0, y: 0.0 }, _pad: [0.0; 2] };
    if GroundModule::ray_check_hit_pos(boma, &start, &ray, &mut out.v, true) { Some(out.v.y) } else { None }
}

// How far to check for the first step
unsafe fn ike_final_first_drop(boma: *mut BattleObjectModuleAccessor) -> f32 {
    if StatusModule::situation_kind(boma) == *SITUATION_KIND_GROUND { FINAL_WAVE_STEP_HEIGHT } else { FINAL_WAVE_AIR_DROP }
}

// Floor height under each step
unsafe fn ike_final_wave_y(agent: &mut L2CAgentBase, side: f32, step: i32) -> Option<f32> {
    let boma = agent.module_accessor;
    let origin_y = PostureModule::pos_y(boma);
    let mut y = origin_y;
    let mut drop = ike_final_first_drop(boma);
    for s in 0..=step {
        let x = PostureModule::pos_x(boma) + PostureModule::lr(boma) * side * ike_final_wave_z(s);
        y = ike_final_floor(boma, x, y, drop)?;
        drop = FINAL_WAVE_STEP_HEIGHT;
    }
    Some(y - origin_y)
}

// STATUS
unsafe extern "C" fn ike_finalhit_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    WorkModule::off_flag(boma, *FIGHTER_IKE_STATUS_FINAL_FLAG_ATTACK_HIT);
    WorkModule::off_flag(boma, *FIGHTER_IKE_STATUS_FINAL_FLAG_SWORD_THROW_START);
    KineticModule::unable_energy_all(boma);
    let motion = if fighter.global_table[SITUATION_KIND] == *SITUATION_KIND_GROUND {
        "final_start_hit"
    } else {
        "final_air_start_hit"
    };
    MotionModule::change_motion(boma, Hash40::new(motion), 0.0, 1.0, false, 0.0, false, false);
    fighter.sub_shift_status_main(L2CValue::Ptr(ike_finalhit_main_loop as *const () as _))
}

unsafe extern "C" fn ike_finalhit_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    if MotionModule::is_end(boma)
    || MotionModule::frame(boma) >= FINAL_SLAM_END_FRAME {
        if fighter.global_table[SITUATION_KIND] == *SITUATION_KIND_GROUND {
            fighter.change_status(FIGHTER_STATUS_KIND_WAIT.into(), false.into());
        } else {
            fighter.change_status(FIGHTER_STATUS_KIND_FALL.into(), false.into());
        }
    }
    0.into()
}

unsafe extern "C" fn ike_finalhit_end(fighter: &mut L2CFighterCommon) -> L2CValue {
    EffectModule::kill_kind(fighter.module_accessor, Hash40::new("ike_lightning_charge"), true, true);
    EffectModule::kill_kind(fighter.module_accessor, Hash40::new("ike_lightning_body"), true, true);  
    EffectModule::kill_kind(fighter.module_accessor, Hash40::new("ike_lightning_axe"), true, true);   
    EffectModule::remove_screen(fighter.module_accessor, Hash40::new("bg_ike_final"), -1);
    smashline::original_status(End, fighter, *FIGHTER_IKE_STATUS_KIND_FINAL_HIT)(fighter)
}

unsafe extern "C" fn ike_final_check_attack(_fighter: &mut L2CFighterCommon, _param_2: &L2CValue, _param_3: &L2CValue) -> L2CValue {
    0.into()
}

pub unsafe fn ike_final_hit_check(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    if StatusModule::status_kind(boma) == *FIGHTER_STATUS_KIND_FINAL
    && (
        AttackModule::is_infliction_status(boma, *COLLISION_KIND_MASK_HIT)
        || AttackModule::is_infliction(boma, *COLLISION_KIND_MASK_HIT)
    ) {
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_FINAL_FLAG_ATTACK_HIT);
    }
}

// ACMD
unsafe extern "C" fn ike_game_finalstart(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::WHOLE_HIT(agent, *HIT_STATUS_XLU);
        macros::CHECK_VALID_FINAL_START_CAMERA(agent, 0, 1, 20, 0, 0, 0);
        camera!(agent, *MA_MSC_CMD_CAMERA_CAM_RECT, 25, 0, 0, 0);
        macros::SLOW_OPPONENT(agent, 4.0, 30.0);
    }
    if !WorkModule::is_flag(agent.module_accessor, *FIGHTER_INSTANCE_WORK_ID_FLAG_DISABLE_FINAL_START_CAMERA) {
        frame(agent.lua_state_agent, 5.0);
        if macros::is_excute(agent) {
            macros::FT_SET_FINAL_FEAR_FACE(agent, 7);
            macros::REQ_FINAL_START_CAMERA(agent, Hash40::new("d04finalstart.nuanmb"), false);
            macros::FT_START_CUTIN(agent);
        }
        frame(agent.lua_state_agent, 7.0);
        if macros::is_excute(agent) {
            SlowModule::set_whole(agent.module_accessor, 20, 0);
        }
    } else if macros::is_excute(agent) {
        macros::CAM_ZOOM_IN_arg5(agent, 5.0, 0.0, PostureModule::scale(agent.module_accessor) * 2.0, 0.0, 0.0);
        macros::FT_START_CUTIN(agent);
    }
    frame(agent.lua_state_agent, 9.0);
    if macros::is_excute(agent) {
        SlowModule::clear_whole(agent.module_accessor);
    }
    frame(agent.lua_state_agent, 13.0);
    if macros::is_excute(agent) {
        WorkModule::on_flag(agent.module_accessor, *FIGHTER_IKE_STATUS_FINAL_FLAG_SWORD_THROW_START);
        macros::ATTACK(agent, 0, 0, Hash40::new("sword"), 5.0, 60, 100, 20, 0, 15.0, 0.0, 8.4, 3.0, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, f32::NAN, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_LL, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_NONE);
        macros::ATTACK(agent, 1, 0, Hash40::new("sword"), 5.0, 60, 100, 20, 0, 15.0, 0.0, 19.4, 3.0, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, f32::NAN, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_LL, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_NONE);
        macros::ATTACK(agent, 2, 0, Hash40::new("top"), 5.0, 60, 100, 20, 0, 15.0, 0.0, 8.0, 7.0, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, f32::NAN, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_LL, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_NONE);
        AttackModule::set_no_dead_all(agent.module_accessor, true, false);
    }
    frame(agent.lua_state_agent, 15.0);
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
    }
    frame(agent.lua_state_agent, 20.0);
    if macros::is_excute(agent) {
        macros::WHOLE_HIT(agent, *HIT_STATUS_NORMAL);
    }
    frame(agent.lua_state_agent, 30.0);
    if macros::is_excute(agent) {
        macros::CAM_ZOOM_OUT(agent);
    }
}

unsafe extern "C" fn ike_effect_finalstart(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        EffectModule::req_screen(agent.module_accessor, Hash40::new("bg_ike_final"), false, false, false);
    }
    frame(agent.lua_state_agent, 8.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("ike_lightning_axe"), Hash40::new("sword"), 0, 12.0, 0, 0, 0, 0, 0.7, true);
        macros::AFTER_IMAGE4_ON_arg29(agent, Hash40::new("tex_ike_sword6"), Hash40::new("tex_ike_sword2"), 7, Hash40::new("sword"), 0.0, 0.1, 0.0, Hash40::new("sword"), -0.0, 15.0, 0.0, true, Hash40::new("null"), Hash40::new("sword"), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0 as u64, *EFFECT_AXIS_X, 0.0 as u64, *TRAIL_BLEND_ALPHA, 101, *TRAIL_CULL_NONE, 1.4, 0.2);
    }
    frame(agent.lua_state_agent, 19.0);
    if macros::is_excute(agent) {
        macros::AFTER_IMAGE_OFF(agent, 2);
    }
    frame(agent.lua_state_agent, 25.0);
    if macros::is_excute(agent) {
        macros::EFFECT_OFF_KIND(agent, Hash40::new("ike_lightning_axe"), false, true);
        EffectModule::remove_screen(agent.module_accessor, Hash40::new("bg_ike_final"), -1);
    }
}

unsafe extern "C" fn ike_game_finalstarthit(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::WHOLE_HIT(agent, *HIT_STATUS_XLU);
        macros::CAM_ZOOM_OUT(agent);
        macros::SLOW_OPPONENT(agent, 20.0, 64.0);
    }
    macros::FT_MOTION_RATE(agent, 52.0 / 6.0);
    frame(agent.lua_state_agent, 6.0);
    macros::FT_MOTION_RATE(agent, 2.0);
    if macros::is_excute(agent) {
        WorkModule::on_flag(agent.module_accessor, FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_ATTACK4_CRIT_ZOOM);
        macros::ATTACK(agent, 0, 0, Hash40::new("top"), 1.0, 361, 100, 10, 0, 22.0, 0.0, 10.0, 16.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, f32::NAN, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE);
        AttackModule::set_no_dead_all(agent.module_accessor, true, false);
    }
    frame(agent.lua_state_agent, 7.0);
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
    }
    frame(agent.lua_state_agent, 11.0);
    macros::FT_MOTION_RATE(agent, 1.0);
    // Summon each individually
    for step in 0..14 {
        if macros::is_excute(agent) {
            if step == 0 {
                macros::ATTACK(agent, 0, 0, Hash40::new("top"), 35.0, 50, 90, 0, 70, 20.0, 0.0, 10.0, 16.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, f32::NAN, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_LL, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_NONE);
                macros::ATTACK(agent, 1, 0, Hash40::new("sword"), 35.0, 50, 90, 0, 70, 10.0, 0.0, 8.8, -2.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, f32::NAN, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_LL, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_NONE);
            }
            if step == 3 {
                AttackModule::clear(agent.module_accessor, 0, false);
                AttackModule::clear(agent.module_accessor, 1, false);
            }
            // Move shockwave
            let z = ike_final_wave_z(step);
            match ike_final_wave_y(agent, 1.0, step) {
                Some(y) => macros::ATTACK(agent, 2, 0, Hash40::new("top"), 18.0, 65, 85, 0, 60, 9.0, 0.0, y + 6.0, z, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, f32::NAN, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE),
                None => { AttackModule::clear(agent.module_accessor, 2, false); }
            }
            match ike_final_wave_y(agent, -1.0, step) {
                Some(y) => macros::ATTACK(agent, 3, 0, Hash40::new("top"), 18.0, 65, 85, 0, 60, 9.0, 0.0, y + 6.0, -z, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, f32::NAN, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE),
                None => { AttackModule::clear(agent.module_accessor, 3, false); }
            }
            for id in 0..4 {
                AttackModule::set_force_reaction(agent.module_accessor, id, true, false);
                AttackModule::set_final_finish_cut_in(agent.module_accessor, id, true, false, -1.0, false);
            }
        }
        wait(agent.lua_state_agent, 1.0);
    }
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
    }
}

unsafe extern "C" fn ike_effect_finalstarthit(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        EffectModule::req_screen(agent.module_accessor, Hash40::new("bg_ike_final"), false, false, false);
        macros::EFFECT_FOLLOW(agent, Hash40::new("ike_lightning_axe"), Hash40::new("sword"), 0, 12.0, 0, 0, 0, 0, 0.8, true);
        macros::EFFECT_FOLLOW(agent, Hash40::new("ike_lightning_charge"), Hash40::new("top"), 0, 7, 0, 0, 0, 0, 1.3, true);
    }
    frame(agent.lua_state_agent, 3.0);
    if macros::is_excute(agent) {
        macros::EFFECT_OFF_KIND(agent, Hash40::new("ike_lightning_axe"), false, true);
        macros::EFFECT_FOLLOW(agent, Hash40::new("ike_lightning_axe"), Hash40::new("sword"), 0, 12.0, 0, 0, 0, 0, 1.6, true);
        macros::EFFECT_FOLLOW(agent, Hash40::new("ike_lightning_body"), Hash40::new("top"), 0, 7, 0, 0, 0, 0, 1.4, true);
    }
    frame(agent.lua_state_agent, 9.0);
    if macros::is_excute(agent) {
        macros::EFFECT_OFF_KIND(agent, Hash40::new("ike_lightning_charge"), false, true);
        macros::LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 2, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
        macros::AFTER_IMAGE4_ON_arg29(agent, Hash40::new("tex_ike_sword6"), Hash40::new("tex_ike_sword2"), 7, Hash40::new("sword"), 0.0, 0.1, 0.0, Hash40::new("sword"), -0.0, 15.0, 0.0, true, Hash40::new("null"), Hash40::new("sword"), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0 as u64, *EFFECT_AXIS_X, 0.0 as u64, *TRAIL_BLEND_ALPHA, 101, *TRAIL_CULL_NONE, 1.4, 0.2);
    }
    frame(agent.lua_state_agent, 11.0);
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("ike_volcano_ground"), Hash40::new("top"), 0, 0, 16, 0, 0, 0, 1.8, 0, 0, 0, 0, 0, 0, true);
        macros::EFFECT(agent, Hash40::new("ike_volcano"), Hash40::new("top"), 0, 0, 16, 0, 0, 0, 1.8, 0, 0, 0, 0, 0, 0, true);
        macros::EFFECT(agent, Hash40::new("ike_volcano_add3"), Hash40::new("top"), 0, 0, 16, 0, 0, 0, 1.4, 0, 0, 0, 0, 0, 0, true);
        macros::EFFECT(agent, Hash40::new("ike_volcano_flash_g"), Hash40::new("top"), 0, 0, 16, 0, 0, 0, 1.8, 0, 0, 0, 0, 0, 0, true);
        macros::EFFECT(agent, Hash40::new("ike_volcano_add4"), Hash40::new("top"), 0, 0, 16, 0, 0, 0, 1.4, 0, 0, 0, 0, 0, 0, true);
        macros::LANDING_EFFECT(agent, Hash40::new("ike_devil_ground"), Hash40::new("top"), 0, 0, 16, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
        // Summon embers
        let boma = agent.module_accessor;
        for z in [-14.0, 0.0, 14.0] {
            let x = PostureModule::pos_x(boma) + PostureModule::lr(boma) * z;
            if let Some(y) = ike_final_floor(boma, x, PostureModule::pos_y(boma), ike_final_first_drop(boma)) {
                macros::EFFECT(agent, Hash40::new("ike_final_ember"), Hash40::new("top"), 0, y - PostureModule::pos_y(boma), z, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
            }
        }
    }
    // Summon each individually
    for step in 0..14 {
        if macros::is_excute(agent) && step % 3 == 1 {
            let z = ike_final_wave_z(step);
            if let Some(y) = ike_final_wave_y(agent, 1.0, step) {
                macros::EFFECT(agent, Hash40::new("ike_volcano_ground"), Hash40::new("top"), 0, y, z, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
                macros::EFFECT(agent, Hash40::new("ike_volcano"), Hash40::new("top"), 0, y, z, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
                macros::EFFECT(agent, Hash40::new("ike_final_ember"), Hash40::new("top"), 0, y, z, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
            }
            if let Some(y) = ike_final_wave_y(agent, -1.0, step) {
                macros::EFFECT(agent, Hash40::new("ike_volcano_ground"), Hash40::new("top"), 0, y, -z, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
                macros::EFFECT(agent, Hash40::new("ike_volcano"), Hash40::new("top"), 0, y, -z, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
                macros::EFFECT(agent, Hash40::new("ike_final_ember"), Hash40::new("top"), 0, y, -z, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
            }
        }
        wait(agent.lua_state_agent, 1.0);
    }
    if macros::is_excute(agent) {
        macros::AFTER_IMAGE_OFF(agent, 3);
        macros::EFFECT_OFF_KIND(agent, Hash40::new("ike_lightning_axe"), false, true);
        macros::EFFECT_OFF_KIND(agent, Hash40::new("ike_lightning_body"), false, true);
    }
    frame(agent.lua_state_agent, 32.0);
    if macros::is_excute(agent) {
        EffectModule::remove_screen(agent.module_accessor, Hash40::new("bg_ike_final"), -1);
    }
}

unsafe extern "C" fn ike_sound_finalstarthit(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if macros::is_excute(agent) {
        macros::PLAY_SE_REMAIN(agent, Hash40::new("vc_ike_final01"));
    }
    frame(agent.lua_state_agent, 9.0);
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new("se_ike_swing_l"));
        macros::PLAY_SE(agent, Hash40::new("se_common_swing_05"));
    }
    frame(agent.lua_state_agent, 11.0);
    if macros::is_excute(agent) {
        macros::PLAY_SE_REMAIN(agent, Hash40::new("se_ike_final05"));
    }
}

unsafe extern "C" fn ike_expression_finalstarthit(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        ItemModule::set_have_item_visibility(agent.module_accessor, false, 0);
        slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
    }
    frame(agent.lua_state_agent, 9.0);
    if macros::is_excute(agent) {
        ControlModule::set_rumble(agent.module_accessor, Hash40::new("rbkind_nohitll"), 0, false, *BATTLE_OBJECT_ID_INVALID as u32);
    }
    frame(agent.lua_state_agent, 11.0);
    if macros::is_excute(agent) {
        macros::QUAKE(agent, *CAMERA_QUAKE_KIND_XL);
        ControlModule::set_rumble(agent.module_accessor, Hash40::new("rbkind_explosionm"), 0, false, *BATTLE_OBJECT_ID_INVALID as u32);
    }
    frame(agent.lua_state_agent, 30.0);
    if macros::is_excute(agent) {
        ItemModule::set_have_item_visibility(agent.module_accessor, true, 0);
    }
}

pub fn install() {
    Agent::new("ike")
        .set_costume(marked_costumes())
        .status(CheckAttack, *FIGHTER_STATUS_KIND_FINAL, ike_final_check_attack)
        .status(Main, *FIGHTER_IKE_STATUS_KIND_FINAL_HIT, ike_finalhit_main)
        .status(End, *FIGHTER_IKE_STATUS_KIND_FINAL_HIT, ike_finalhit_end)
        .game_acmd("game_finalstart", ike_game_finalstart, Default)
        .game_acmd("game_finalairstart", ike_game_finalstart, Default)
        .effect_acmd("effect_finalstart", ike_effect_finalstart, Default)
        .effect_acmd("effect_finalairstart", ike_effect_finalstart, Default)
        .game_acmd("game_finalstarthit", ike_game_finalstarthit, Default)
        .game_acmd("game_finalairstarthit", ike_game_finalstarthit, Default)
        .effect_acmd("effect_finalstarthit", ike_effect_finalstarthit, Default)
        .effect_acmd("effect_finalairstarthit", ike_effect_finalstarthit, Default)
        .sound_acmd("sound_finalstarthit", ike_sound_finalstarthit, Default)
        .sound_acmd("sound_finalairstarthit", ike_sound_finalstarthit, Default)
        .expression_acmd("expression_finalstarthit", ike_expression_finalstarthit, Default)
        .expression_acmd("expression_finalairstarthit", ike_expression_finalstarthit, Default)
        .install();
}
