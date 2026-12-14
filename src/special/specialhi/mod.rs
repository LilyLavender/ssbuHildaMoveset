use super::*;

const AIM_WORK_ID: i32 = FIGHTER_IKE_INSTANCE_WORK_ID_INT_LIGHTNING_AIM;
const ARROW_WORK_ID: i32 = FIGHTER_IKE_INSTANCE_WORK_ID_INT_LIGHTNING_ARROW;
const PULL_FX_WORK_ID: i32 = FIGHTER_IKE_INSTANCE_WORK_ID_INT_LIGHTNING_PULL_FX;
const RUSH_FRAMES_WORK_ID: i32 = FIGHTER_IKE_INSTANCE_WORK_ID_INT_LIGHTNING_RUSH_FRAMES;
const CHARGE_PCT_WORK_ID: i32 = FIGHTER_IKE_INSTANCE_WORK_ID_INT_LIGHTNING_CHARGE_PCT;

const FOLLOW_EFFECTS: [&str; 4] = ["ike_lightning_charge", "ike_lightning_body", "ike_lightning_axe", "sys_speedbooster"];

// Kill all effects for the move
unsafe fn ike_lightning_kill_fx(boma: *mut BattleObjectModuleAccessor) {
    for name in FOLLOW_EFFECTS.iter() {
        EffectModule::kill_kind(boma, Hash40::new(name), true, true);
    }
}

unsafe fn ike_lightning_kill_handle(boma: *mut BattleObjectModuleAccessor, work_id: i32) {
    let handle = WorkModule::get_int(boma, work_id) as u32;
    if handle != 0 {
        EffectModule::kill(boma, handle, true, true);
        WorkModule::set_int(boma, 0, work_id);
    }
}

// Stick direction as a relative facing angle
unsafe fn ike_lightning_stick_angle(boma: *mut BattleObjectModuleAccessor) -> Option<f32> {
    let stick_x = ControlModule::get_stick_x(boma) * PostureModule::lr(boma);
    let stick_y = ControlModule::get_stick_y(boma);
    if (stick_x * stick_x + stick_y * stick_y).sqrt() < LIGHTNING_AIM_DEADZONE {
        return None;
    }
    Some(stick_y.atan2(stick_x).to_degrees())
}

unsafe fn ike_lightning_global_angle(boma: *mut BattleObjectModuleAccessor, aim: f32) -> f32 {
    if PostureModule::lr(boma) < 0.0 { 180.0 - aim } else { aim }
}

// Spawn absorption fx
unsafe fn ike_lightning_pull_fx_on(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let pos = Vector3f { x: 0.0, y: LIGHTNING_CENTER_OFFSET_Y, z: 0.0 };
    let rot = Vector3f { x: 0.0, y: 0.0, z: 0.0 };
    let handle = EffectModule::req_follow(boma, Hash40::new("sys_absorption"), Hash40::new("top"), &pos, &rot, 1.8, true, 0, 0, 0, 0, 0, false, false) as u32;
    WorkModule::set_int(boma, handle as i32, PULL_FX_WORK_ID);
}

// Set the position of the arrow
unsafe fn ike_lightning_arrow_pose(boma: *mut BattleObjectModuleAccessor) -> (Vector3f, Vector3f) {
    let aim = ike_lightning_stick_angle(boma).unwrap_or(90.0);
    let global = ike_lightning_global_angle(boma, aim);
    let center = *PostureModule::pos(boma);
    let pos = Vector3f {
        x: center.x + global.to_radians().cos() * LIGHTNING_ARROW_RADIUS,
        y: center.y + LIGHTNING_CENTER_OFFSET_Y + global.to_radians().sin() * LIGHTNING_ARROW_RADIUS,
        z: center.z,
    };
    let rot = Vector3f { x: 0.0, y: 0.0, z: global + LIGHTNING_ARROW_ROT_OFFSET };
    (pos, rot)
}

// Summon arrow
unsafe fn ike_lightning_arrow_on(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let (pos, rot) = ike_lightning_arrow_pose(boma);
    let handle = EffectModule::req(boma, Hash40::new("sys_direction"), &pos, &rot, LIGHTNING_ARROW_SCALE, 0, -1, false, 0) as u32;
    let team = smash::app::FighterUtil::get_team_color(boma);
    let color = smash::app::FighterUtil::get_effect_team_color(smash::app::EColorKind(team as i32), Hash40::new("direction_effect_color"));
    EffectModule::set_rgb(boma, handle, color.x(), color.y(), color.z());
    let squish = Vector3f { x: LIGHTNING_ARROW_SCALE_X, y: LIGHTNING_ARROW_SCALE_Y, z: 1.0 };
    EffectModule::set_scale(boma, handle, &squish);
    WorkModule::set_int(boma, handle as i32, ARROW_WORK_ID);
}

// Update arrow
unsafe fn ike_lightning_arrow_update(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let handle = WorkModule::get_int(boma, ARROW_WORK_ID) as u32;
    if handle == 0 { return; }

    let (pos, rot) = ike_lightning_arrow_pose(boma);
    EffectModule::set_pos(boma, handle, &pos);
    EffectModule::set_rot(boma, handle, &rot);
}

// Cos and sin components of speed based on angle
unsafe fn ike_lightning_rush_velocity(boma: *mut BattleObjectModuleAccessor) -> (f32, f32) {
    let aim = (WorkModule::get_int(boma, AIM_WORK_ID) as f32).to_radians();
    (aim.cos() * LIGHTNING_RUSH_SPEED * PostureModule::lr(boma), aim.sin() * LIGHTNING_RUSH_SPEED)
}

// Tilt model based on angle
pub unsafe fn ike_lightning_apply_tilt(boma: *mut BattleObjectModuleAccessor) {
    let aim = WorkModule::get_int(boma, AIM_WORK_ID) as f32;
    let global = ike_lightning_global_angle(boma, aim);
    let rot = Vector3f { x: ((global + 270.0) * -1.0 * PostureModule::lr(boma)) % 360.0, y: 0.0, z: 0.0 };
    ModelModule::set_joint_rotate(boma, Hash40::new("rot"), &rot, smash::app::MotionNodeRotateCompose { _address: *MOTION_NODE_ROTATE_COMPOSE_AFTER as u8 }, smash::app::MotionNodeRotateOrder { _address: *MOTION_NODE_ROTATE_ORDER_XYZ as u8 });
}

// Whether rush is occuring
pub unsafe fn ike_lightning_is_rushing(fighter: &mut L2CFighterCommon) -> bool {
    let boma = fighter.module_accessor;

    StatusModule::status_kind(boma) == *FIGHTER_IKE_STATUS_KIND_SPECIAL_HI_2
    && fighter.global_table[STATUS_FRAME].get_i32() < WorkModule::get_int(boma, RUSH_FRAMES_WORK_ID)
}

// Apply energy from rush
unsafe fn ike_lightning_rush_apply(fighter: &mut L2CFighterCommon, vx: f32, vy: f32) {
    let boma = fighter.module_accessor;
    KineticModule::unable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
    sv_kinetic_energy!(set_speed, fighter, *FIGHTER_KINETIC_ENERGY_ID_MOTION, vx, vy);
}

// Transition from end of rush to start of special fall (applies a little bit of momentum)
unsafe fn ike_lightning_start_coast(fighter: &mut L2CFighterCommon, vx: f32, vy: f32) {
    let boma = fighter.module_accessor;
    let zero = Vector3f { x: 0.0, y: 0.0, z: 0.0 };
    ModelModule::set_joint_rotate(boma, Hash40::new("rot"), &zero, smash::app::MotionNodeRotateCompose { _address: *MOTION_NODE_ROTATE_COMPOSE_AFTER as u8 }, smash::app::MotionNodeRotateOrder { _address: *MOTION_NODE_ROTATE_ORDER_XYZ as u8 });
    AttackModule::clear_all(boma);
    EffectModule::kill_kind(boma, Hash40::new("sys_speedbooster"), true, true);
    KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_FALL);
    sv_kinetic_energy!(reset_energy, fighter, *FIGHTER_KINETIC_ENERGY_ID_CONTROL, *ENERGY_CONTROLLER_RESET_TYPE_FALL_ADJUST_NO_CAP, vx * LIGHTNING_RUSH_END_SPEED_MUL, 0.0, 0.0, 0.0, 0.0);
    sv_kinetic_energy!(reset_energy, fighter, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY, *ENERGY_GRAVITY_RESET_TYPE_GRAVITY, 0.0, vy * LIGHTNING_RUSH_END_SPEED_MUL, 0.0, 0.0, 0.0);
    KineticModule::enable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_CONTROL);
    KineticModule::enable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
    MotionModule::change_motion(boma, Hash40::new("fall_special"), 0.0, 1.0, false, 0.0, false, false);
}

// STATUS (charge)
unsafe extern "C" fn ike_specialhi_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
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
        (*FIGHTER_LOG_MASK_FLAG_ATTACK_KIND_SPECIAL_HI | *FIGHTER_LOG_MASK_FLAG_ACTION_CATEGORY_ATTACK | *FIGHTER_LOG_MASK_FLAG_ACTION_TRIGGER_ON) as u64,
        FIGHTER_STATUS_ATTR_START_TURN.into(),
        FIGHTER_POWER_UP_ATTACK_BIT_SPECIAL_HI.into(),
        0
    );
    0.into()
}

unsafe extern "C" fn ike_specialhi_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;

    // Set motion, kinetic, energy
    PostureModule::set_stick_lr(boma, 0.0);
    PostureModule::update_rot_y_lr(boma);
    if StatusModule::situation_kind(boma) == *SITUATION_KIND_GROUND {
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_GROUND_STOP);
        GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP_ATTACK));
        MotionModule::change_motion(boma, Hash40::new("special_hi_1"), 0.0, 1.0, false, 0.0, false, false);
    } else {
        GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
        KineticModule::unable_energy_all(boma);
        KineticModule::clear_speed_all(boma);
        MotionModule::change_motion(boma, Hash40::new("special_air_hi_1"), 0.0, 1.0, false, 0.0, false, false);
    }

    // Spawn arrow
    ike_lightning_pull_fx_on(fighter);
    ike_lightning_arrow_on(fighter);

    fighter.sub_shift_status_main(L2CValue::Ptr(ike_specialhi_main_loop as *const () as _))
}

unsafe extern "C" fn ike_specialhi_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let frame = fighter.global_table[STATUS_FRAME].get_i32();

    // Pause motion
    if MotionModule::frame(boma) >= LIGHTNING_CHARGE_POSE_FRAME {
        MotionModule::set_rate(boma, 0.0);
    }

    // Landing during charge
    if fighter.global_table[SITUATION_KIND].get_i32() == *SITUATION_KIND_GROUND
    && fighter.global_table[PREV_SITUATION_KIND].get_i32() == *SITUATION_KIND_AIR {
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_GROUND_STOP);
        KineticModule::clear_speed_all(boma);
        GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP_ATTACK));
    }

    // Handle airborne movement
    if StatusModule::situation_kind(boma) == *SITUATION_KIND_AIR
    && frame == LIGHTNING_CHARGE_HOVER_FRAME {
        sv_kinetic_energy!(reset_energy, fighter, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY, *ENERGY_GRAVITY_RESET_TYPE_GRAVITY, 0.0, 0.0, 0.0, 0.0, 0.0);
        sv_kinetic_energy!(set_accel, fighter, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY, -LIGHTNING_CHARGE_FALL_ACCEL);
        sv_kinetic_energy!(set_limit_speed, fighter, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY, LIGHTNING_CHARGE_FALL_SPEED);
        KineticModule::enable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
    }

    // Update arrow
    ike_lightning_arrow_update(fighter);

    // Summon lightning pull hitbox
    let tick = frame - LIGHTNING_TICK_START;
    if tick >= 0 {
        let phase = tick % LIGHTNING_TICK_INTERVAL;
        if phase == 0 {
            macros::ATTACK(fighter, 0, 0, Hash40::new("top"), 0.8, 366, 100, 45, 0, 20.0, 0.0, LIGHTNING_CENTER_OFFSET_Y, 0.0, None, None, None, 0.3, 0.6, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_OBJECT);
        } else if phase == 2 {
            AttackModule::clear(boma, 0, false);
        }
    }

    // Trans to rush when charge stops
    let held = ControlModule::check_button_on(boma, *CONTROL_PAD_BUTTON_SPECIAL);
    if frame >= LIGHTNING_CHARGE_MAX_FRAME || (frame >= LIGHTNING_CHARGE_MIN_FRAME && !held) {
        let charge = ((frame - LIGHTNING_CHARGE_MIN_FRAME) as f32 / (LIGHTNING_CHARGE_MAX_FRAME - LIGHTNING_CHARGE_MIN_FRAME) as f32).clamp(0.0, 1.0);
        let rush_frames = LIGHTNING_RUSH_FRAMES_MIN as f32 + (LIGHTNING_RUSH_FRAMES - LIGHTNING_RUSH_FRAMES_MIN) as f32 * charge;
        WorkModule::set_int(boma, rush_frames.round() as i32, RUSH_FRAMES_WORK_ID);
        WorkModule::set_int(boma, (charge * 100.0).round() as i32, CHARGE_PCT_WORK_ID);
        fighter.change_status(FIGHTER_IKE_STATUS_KIND_SPECIAL_HI_2.into(), false.into());
        return 1.into();
    }
    0.into()
}

unsafe extern "C" fn ike_specialhi_end(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    AttackModule::clear_all(boma);
    MotionModule::set_rate(boma, 1.0);
    ike_lightning_kill_handle(boma, ARROW_WORK_ID);
    ike_lightning_kill_handle(boma, PULL_FX_WORK_ID);
    ike_lightning_kill_fx(boma);
    0.into()
}

// STATUS (rush)
unsafe extern "C" fn ike_specialhi2_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    StatusModule::init_settings(
        fighter.module_accessor,
        smash::app::SituationKind(*SITUATION_KIND_NONE),
        *FIGHTER_KINETIC_TYPE_MOTION_AIR,
        GROUND_CORRECT_KIND_AIR.into(),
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
        (*FIGHTER_LOG_MASK_FLAG_ATTACK_KIND_SPECIAL_HI | *FIGHTER_LOG_MASK_FLAG_ACTION_CATEGORY_ATTACK | *FIGHTER_LOG_MASK_FLAG_ACTION_TRIGGER_ON) as u64,
        FIGHTER_STATUS_ATTR_START_TURN.into(),
        FIGHTER_POWER_UP_ATTACK_BIT_SPECIAL_HI.into(),
        0
    );
    0.into()
}

unsafe extern "C" fn ike_specialhi2_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;

    // Reverse facing based on angle
    let mut aim = 90.0f32;
    if let Some(angle) = ike_lightning_stick_angle(boma) {
        let backward = angle.abs() > 90.0 + LIGHTNING_AIM_TURN_MARGIN;
        if backward {
            PostureModule::reverse_lr(boma);
            PostureModule::update_rot_y_lr(boma);
        }
        let front = if backward { 180.0 - angle.abs() } else { angle.abs().min(90.0) };
        aim = if angle < 0.0 { -front } else { front };
    }
    WorkModule::set_int(boma, aim.round() as i32, AIM_WORK_ID);

    // Leave ground
    if StatusModule::situation_kind(boma) == *SITUATION_KIND_GROUND {
        StatusModule::set_situation_kind(boma, smash::app::SituationKind(*SITUATION_KIND_AIR), true);
    }
    GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
    KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_MOTION_AIR);
    let (vx, vy) = ike_lightning_rush_velocity(boma);
    ike_lightning_rush_apply(fighter, vx, vy);

    MotionModule::change_motion(boma, Hash40::new("special_air_hi_2"), 0.0, 1.0, false, 0.0, false, false);
    fighter.sub_shift_status_main(L2CValue::Ptr(ike_specialhi2_main_loop as *const () as _))
}

unsafe extern "C" fn ike_specialhi2_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let frame = fighter.global_table[STATUS_FRAME].get_i32();
    let rush_end = WorkModule::get_int(boma, RUSH_FRAMES_WORK_ID);
    let (vx, vy) = ike_lightning_rush_velocity(boma);

    // Apply or stop rush speed
    if frame < rush_end {
        ike_lightning_rush_apply(fighter, vx, vy);
    } else if frame == rush_end {
        ike_lightning_start_coast(fighter, vx, vy);
    }

    // Handle hitting surfaces
    if frame >= 1 {
        // Handle transitioning into special fall if touching a wall
        let into_wall = (vx < -0.1 && GroundModule::is_touch(boma, *GROUND_TOUCH_FLAG_LEFT as u32))
        || (vx > 0.1 && GroundModule::is_touch(boma, *GROUND_TOUCH_FLAG_RIGHT as u32));
        if frame < rush_end && into_wall {
            ike_lightning_start_coast(fighter, 0.0, 0.0);
            fighter.change_status(FIGHTER_STATUS_KIND_FALL_SPECIAL.into(), false.into());
            return 1.into();
        }

        // Trans into landing if hitting a floor while falling
        let falling = if frame < rush_end { vy <= 0.0 } else { KineticModule::get_sum_speed_y(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN) <= 0.0 };
        if falling && (GroundModule::is_touch(boma, *GROUND_TOUCH_FLAG_DOWN as u32) || StatusModule::situation_kind(boma) == *SITUATION_KIND_GROUND) {
            fighter.change_status(FIGHTER_STATUS_KIND_LANDING_FALL_SPECIAL.into(), false.into());
            return 1.into();
        }
    }

    // Transition into special fall at end
    if frame >= rush_end + LIGHTNING_COAST_FRAMES {
        fighter.change_status(FIGHTER_STATUS_KIND_FALL_SPECIAL.into(), false.into());
        return 1.into();
    }
    0.into()
}

unsafe extern "C" fn ike_specialhi2_end(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let zero = Vector3f { x: 0.0, y: 0.0, z: 0.0 };
    ModelModule::set_joint_rotate(boma, Hash40::new("rot"), &zero, smash::app::MotionNodeRotateCompose { _address: *MOTION_NODE_ROTATE_COMPOSE_AFTER as u8 }, smash::app::MotionNodeRotateOrder { _address: *MOTION_NODE_ROTATE_ORDER_XYZ as u8 });
    AttackModule::clear_all(boma);
    ike_lightning_kill_fx(boma);
    0.into()
}

unsafe extern "C" fn ike_specialhi2_exec(fighter: &mut L2CFighterCommon) -> L2CValue {
    if ike_lightning_is_rushing(fighter) {
        ike_lightning_apply_tilt(fighter.module_accessor);
    }
    smashline::original_status(Exec, fighter, *FIGHTER_IKE_STATUS_KIND_SPECIAL_HI_2)(fighter)
}

unsafe extern "C" fn ike_specialhi2_exec_stop(fighter: &mut L2CFighterCommon) -> L2CValue {
    if ike_lightning_is_rushing(fighter) {
        ike_lightning_apply_tilt(fighter.module_accessor);
    }
    0.into()
}

// Ensure other specialhi statuses trans to special fall if they're reached
unsafe extern "C" fn ike_specialhi_leftover_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    fighter.change_status(FIGHTER_STATUS_KIND_FALL_SPECIAL.into(), false.into());
    1.into()
}

// ACMD
unsafe extern "C" fn empty(_agent: &mut L2CAgentBase) {}

unsafe extern "C" fn ike_effect_specialhi1(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("ike_lightning_charge"), Hash40::new("top"), 0, 7, 0, 0, 0, 0, 1.3, true);
        macros::EFFECT_FOLLOW(agent, Hash40::new("ike_lightning_body"), Hash40::new("top"), 0, LIGHTNING_CENTER_OFFSET_Y, 0, 0, 0, 0, 1.2, true);
        macros::EFFECT_FOLLOW(agent, Hash40::new("ike_lightning_axe"), Hash40::new("sword"), 0, 12.0, 0, 0, 0, 0, 0.7, true);
    }
}

unsafe extern "C" fn ike_sound_specialhi1(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if macros::is_excute(agent) {
        macros::PLAY_STATUS(agent, Hash40::new("se_ike_special_n01"));
        macros::PLAY_SE(agent, Hash40::new("se_common_electric_hit_s"));
    }
}

unsafe extern "C" fn ike_game_specialhi2(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if macros::is_excute(agent) {
        let aim = WorkModule::get_int(agent.module_accessor, AIM_WORK_ID);
        let angle = aim.rem_euclid(360) as u64;
        let charge = WorkModule::get_int(agent.module_accessor, CHARGE_PCT_WORK_ID) as f32 / 100.0;
        let mut damage = LIGHTNING_RUSH_DAMAGE_MIN + (LIGHTNING_RUSH_DAMAGE - LIGHTNING_RUSH_DAMAGE_MIN) * charge;
        let mut kbg = LIGHTNING_RUSH_KBG;
        let mut bkb = LIGHTNING_RUSH_BKB;
        if (aim as f32) < -LIGHTNING_SPIKE_ANGLE {
            damage *= LIGHTNING_SPIKE_DAMAGE_MUL;
            kbg = (kbg as f32 * LIGHTNING_SPIKE_KB_MUL) as i32;
            bkb = (bkb as f32 * LIGHTNING_SPIKE_KB_MUL) as i32;
        }
        macros::ATTACK(agent, 0, 0, Hash40::new("sword"), damage, angle, kbg, 0, bkb, 5.5, 0.0, 8.8, -1.0, None, None, None, 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_SWORD);
        macros::ATTACK(agent, 1, 0, Hash40::new("top"), damage - 2.0, angle, kbg, 0, bkb, 6.0, 0.0, 8.0, 0.0, None, None, None, 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_BODY);
    }
}

unsafe extern "C" fn ike_effect_specialhi2(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("sys_speedbooster"), Hash40::new("rot"), 0, 5, 0, -90, 0, 0, 1.3, true);
    }
}

unsafe extern "C" fn ike_sound_specialhi2(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new("vc_ike_attack06"));
        macros::PLAY_SE(agent, Hash40::new("se_ike_special_h03"));
    }
}

pub fn install() {
    Agent::new("ike")
        .set_costume(marked_costumes())
        // Charge
        .status(Pre, *FIGHTER_STATUS_KIND_SPECIAL_HI, ike_specialhi_pre)
        .status(Main, *FIGHTER_STATUS_KIND_SPECIAL_HI, ike_specialhi_main)
        .status(End, *FIGHTER_STATUS_KIND_SPECIAL_HI, ike_specialhi_end)
        .game_acmd("game_specialhi1", empty, Default)
        .game_acmd("game_specialairhi1", empty, Default)
        .effect_acmd("effect_specialhi1", ike_effect_specialhi1, Default)
        .effect_acmd("effect_specialairhi1", ike_effect_specialhi1, Default)
        .sound_acmd("sound_specialhi1", ike_sound_specialhi1, Default)
        .sound_acmd("sound_specialairhi1", ike_sound_specialhi1, Default)
        .expression_acmd("expression_specialhi1", empty, Default)
        .expression_acmd("expression_specialairhi1", empty, Default)
        // Rush
        .status(Pre, *FIGHTER_IKE_STATUS_KIND_SPECIAL_HI_2, ike_specialhi2_pre)
        .status(Main, *FIGHTER_IKE_STATUS_KIND_SPECIAL_HI_2, ike_specialhi2_main)
        .status(End, *FIGHTER_IKE_STATUS_KIND_SPECIAL_HI_2, ike_specialhi2_end)
        .status(Exec, *FIGHTER_IKE_STATUS_KIND_SPECIAL_HI_2, ike_specialhi2_exec)
        .status(ExecStop, *FIGHTER_IKE_STATUS_KIND_SPECIAL_HI_2, ike_specialhi2_exec_stop)
        .game_acmd("game_specialhi2", ike_game_specialhi2, Default)
        .game_acmd("game_specialairhi2", ike_game_specialhi2, Default)
        .effect_acmd("effect_specialhi2", ike_effect_specialhi2, Default)
        .effect_acmd("effect_specialairhi2", ike_effect_specialhi2, Default)
        .sound_acmd("sound_specialhi2", ike_sound_specialhi2, Default)
        .sound_acmd("sound_specialairhi2", ike_sound_specialhi2, Default)
        .expression_acmd("expression_specialhi2", empty, Default)
        .expression_acmd("expression_specialairhi2", empty, Default)
        // specialhi 3 & 4
        .status(Main, *FIGHTER_IKE_STATUS_KIND_SPECIAL_HI_3, ike_specialhi_leftover_main)
        .status(Main, *FIGHTER_IKE_STATUS_KIND_SPECIAL_HI_4, ike_specialhi_leftover_main)
        .game_acmd("game_specialhi3", empty, Default)
        .effect_acmd("effect_specialhi3", empty, Default)
        .sound_acmd("sound_specialhi3", empty, Default)
        .expression_acmd("expression_specialhi3", empty, Default)
        .game_acmd("game_specialhi4", empty, Default)
        .effect_acmd("effect_specialhi4", empty, Default)
        .sound_acmd("sound_specialhi4", empty, Default)
        .expression_acmd("expression_specialhi4", empty, Default)
        .install();
}
