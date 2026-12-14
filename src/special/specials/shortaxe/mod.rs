use super::*;

// shortaxe status_kinds
pub const SHORTAXE_STATUS_KIND_HELD: i32 = 0x0;
pub const SHORTAXE_STATUS_KIND_FLY: i32 = 0x1;
// shortaxe
const SHORTAXE_HAND_JOINT: &str = "havel";  // bone to attach shortaxe to

// STATUS (held)
unsafe extern "C" fn ike_shortaxe_held_pre(weapon: &mut L2CWeaponCommon) -> L2CValue {
    StatusModule::init_settings(
        weapon.module_accessor,
        smash::app::SituationKind(*SITUATION_KIND_AIR),
        *WEAPON_KINETIC_TYPE_NONE,
        GROUND_CORRECT_KIND_NONE.into(),
        smash::app::GroundCliffCheckKind(0),
        false,
        WEAPON_STATUS_WORK_KEEP_FLAG_NONE_FLAG.into(),
        *WEAPON_STATUS_WORK_KEEP_FLAG_NONE_INT,
        WEAPON_STATUS_WORK_KEEP_FLAG_NONE_FLOAT.into(),
        0
    );
    0.into()
}

unsafe extern "C" fn ike_shortaxe_held_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let owner_boma = ike_shortaxe_owner_boma(weapon);
    let axe_id = (*(weapon.module_accessor)).battle_object_id as u64;
    WorkModule::set_int64(owner_boma, axe_id, FIGHTER_IKE_INSTANCE_WORK_ID_INT_SHORTAXE_ID);
    MotionModule::change_motion(weapon.module_accessor, Hash40::new("haved"), 0.0, 1.0, false, 0.0, false, false);
    ike_shortaxe_follow_hand(weapon);
    weapon.fastshift(L2CValue::Ptr(ike_shortaxe_held_main_loop as *const () as _))
}

unsafe extern "C" fn ike_shortaxe_held_main_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    ike_shortaxe_follow_hand(weapon);
    0.into()
}

unsafe extern "C" fn ike_shortaxe_held_end(_weapon: &mut L2CWeaponCommon) -> L2CValue {
    return 0.into();
}

// If shortaxe currently exists (workaround since is_exist doesn't work for cloned articles once they've been shot)
pub unsafe fn ike_shortaxe_is_exist(owner_boma: *mut BattleObjectModuleAccessor) -> bool {
    let axe_id = WorkModule::get_int64(owner_boma, FIGHTER_IKE_INSTANCE_WORK_ID_INT_SHORTAXE_ID);
    axe_id != 0 && sv_battle_object::is_active(axe_id as u32)
}

unsafe fn ike_shortaxe_owner_boma(weapon: &mut L2CWeaponCommon) -> *mut BattleObjectModuleAccessor {
    sv_battle_object::module_accessor((WorkModule::get_int(weapon.module_accessor, *WEAPON_INSTANCE_WORK_ID_INT_LINK_OWNER)) as u32)
}

// fixes an annoying crash
#[repr(C, align(16))]
struct JointOut {
    v: Vector3f,
    _pad: f32,
}

unsafe fn ike_shortaxe_joint_position(boma: *mut BattleObjectModuleAccessor, joint: &str) -> Vector3f {
    let mut out = JointOut { v: Vector3f { x: 0.0, y: 0.0, z: 0.0 }, _pad: 0.0 };
    ModelModule::joint_global_position(boma, Hash40::new(joint), &mut out.v, true);
    out.v
}

unsafe fn ike_shortaxe_joint_rotation(boma: *mut BattleObjectModuleAccessor, joint: &str) -> Vector3f {
    let mut out = JointOut { v: Vector3f { x: 0.0, y: 0.0, z: 0.0 }, _pad: 0.0 };
    ModelModule::joint_global_rotation(boma, Hash40::new(joint), &mut out.v, true);
    out.v
}

// Rotates a vector by Euler angles in degrees (x, then y, then z) :D
fn rotate_euler(v: Vector3f, rot: Vector3f) -> Vector3f {
    let (sx, cx) = rot.x.to_radians().sin_cos();
    let (sy, cy) = rot.y.to_radians().sin_cos();
    let (sz, cz) = rot.z.to_radians().sin_cos();
    // Rx
    let (x, y, z) = (v.x, v.y * cx - v.z * sx, v.y * sx + v.z * cx);
    // Ry
    let (x, y, z) = (x * cy + z * sy, y, -x * sy + z * cy);
    // Rz
    Vector3f { x: x * cz - y * sz, y: x * sz + y * cz, z }
}

// Position the held axe's origin goes to so the hand grips near the end of the handle
unsafe fn ike_shortaxe_hand_pos(owner_boma: *mut BattleObjectModuleAccessor) -> Vector3f {
    let mut pos = ike_shortaxe_joint_position(owner_boma, SHORTAXE_HAND_JOINT);
    let grip = rotate_euler(Vector3f { x: 0.0, y: SHORTAXE_HELD_GRIP_OFFSET, z: 0.0 }, ike_shortaxe_joint_rotation(owner_boma, SHORTAXE_HAND_JOINT));
    pos.x += grip.x;
    pos.y += grip.y;
    pos.z += grip.z;
    pos
}

// Links axe to Hilda's hand
unsafe fn ike_shortaxe_follow_hand(weapon: &mut L2CWeaponCommon) {
    let owner_boma = ike_shortaxe_owner_boma(weapon);
    let pos = ike_shortaxe_hand_pos(owner_boma);
    PostureModule::set_pos(weapon.module_accessor, &pos);
    let rot = ike_shortaxe_joint_rotation(owner_boma, SHORTAXE_HAND_JOINT);
    PostureModule::set_rot(weapon.module_accessor, &rot, 0);
}

// Remove shortaxe
unsafe fn ike_shortaxe_vanish(weapon: &mut L2CWeaponCommon) {
    let owner_boma = ike_shortaxe_owner_boma(weapon);
    let pos = *PostureModule::pos(weapon.module_accessor);
    let rot = Vector3f { x: 0.0, y: 0.0, z: 0.0 };
    EffectModule::req(owner_boma, Hash40::new("sys_misfire"), &pos, &rot, 1.2, 0, -1, false, 0);
    notify_event_msc_cmd!(weapon, Hash40::new("wn_msc_cmd_self_wn_remove"));
}

// Plant shortaxe in the surface
unsafe fn ike_shortaxe_plant(weapon: &mut L2CWeaponCommon, surface_angle: f32) {
    let facing = PostureModule::lr(weapon.module_accessor);
    let lean = (sv_math::rand(hash40("fighter"), SHORTAXE_PLANTED_LEAN_MAX - SHORTAXE_PLANTED_LEAN_MIN + 1) + SHORTAXE_PLANTED_LEAN_MIN) as f32;
    let rot_z = (lean - surface_angle) * facing * -1.0;
    PostureModule::set_rot(weapon.module_accessor, &Vector3f { x: 0.0, y: 90.0, z: rot_z }, 0);
    WorkModule::on_flag(weapon.module_accessor, WEAPON_IKE_SHORTAXE_INSTANCE_WORK_ID_FLAG_PLANTED);
    WorkModule::set_int(weapon.module_accessor, SHORTAXE_PLANTED_LIFE, *WEAPON_INSTANCE_WORK_ID_INT_LIFE);
    sv_kinetic_energy!(set_speed, weapon, *WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, 0.0, 0.0);
    macros::EFFECT_OFF_KIND(weapon, Hash40::new("ike_axe_blur"), false, true);
    macros::EFFECT(weapon, Hash40::new("sys_landing_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    macros::PLAY_SE(weapon, Hash40::new("se_common_sword_hit_m"));
    ike_shortaxe_planted_attack(weapon);
}

unsafe fn ike_shortaxe_planted_attack(weapon: &mut L2CWeaponCommon) {
    AttackModule::clear_all(weapon.module_accessor);
    macros::ATTACK(weapon, 0, 0, Hash40::new("axe"), SHORTAXE_PLANTED_DAMAGE, SHORTAXE_PLANTED_ANGLE, SHORTAXE_PLANTED_KBG, 0, SHORTAXE_PLANTED_BKB, SHORTAXE_PLANTED_SIZE, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_OBJECT);
}

// STATUS (fly)
unsafe extern "C" fn ike_shortaxe_fly_pre(weapon: &mut L2CWeaponCommon) -> L2CValue {
    StatusModule::init_settings(
        weapon.module_accessor,
        smash::app::SituationKind(*SITUATION_KIND_AIR),
        *WEAPON_KINETIC_TYPE_NORMAL,
        GROUND_CORRECT_KIND_AIR.into(),
        smash::app::GroundCliffCheckKind(0),
        false,
        WEAPON_STATUS_WORK_KEEP_FLAG_NONE_FLAG.into(),
        *WEAPON_STATUS_WORK_KEEP_FLAG_NONE_INT,
        WEAPON_STATUS_WORK_KEEP_FLAG_NONE_FLOAT.into(),
        0
    );
    0.into()
}

unsafe extern "C" fn ike_shortaxe_fly_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    WorkModule::set_int(weapon.module_accessor, SHORTAXE_LIFE, *WEAPON_INSTANCE_WORK_ID_INT_LIFE);
    WorkModule::set_int(weapon.module_accessor, SHORTAXE_LIFE, *WEAPON_INSTANCE_WORK_ID_INT_INIT_LIFE);
    // Leave from hand
    let owner_boma = ike_shortaxe_owner_boma(weapon);
    PostureModule::set_lr(weapon.module_accessor, PostureModule::lr(owner_boma));
    let mut pos = ike_shortaxe_hand_pos(owner_boma);
    pos.y += SHORTAXE_THROW_OFFSET_Y;
    pos.z = 0.0;
    PostureModule::set_pos(weapon.module_accessor, &pos);
    let stick_y = ControlModule::get_stick_y(owner_boma);
    let (speed_x, speed_y, gravity) = if stick_y > SHORTAXE_ARC_STICK_FULL {
        (SHORTAXE_HI_SPEED_X, SHORTAXE_HI_SPEED_Y, SHORTAXE_HI_GRAVITY)
    } else if stick_y > SHORTAXE_ARC_STICK_HALF {
        (SHORTAXE_HI_HALF_SPEED_X, SHORTAXE_HI_HALF_SPEED_Y, SHORTAXE_HI_HALF_GRAVITY)
    } else if stick_y < -SHORTAXE_ARC_STICK_FULL {
        (SHORTAXE_LW_SPEED_X, SHORTAXE_LW_SPEED_Y, SHORTAXE_LW_GRAVITY)
    } else if stick_y < -SHORTAXE_ARC_STICK_HALF {
        (SHORTAXE_LW_HALF_SPEED_X, SHORTAXE_LW_HALF_SPEED_Y, SHORTAXE_LW_HALF_GRAVITY)
    } else {
        (SHORTAXE_N_SPEED_X, SHORTAXE_N_SPEED_Y, SHORTAXE_N_GRAVITY)
    };
    WorkModule::set_float(weapon.module_accessor, gravity, WEAPON_IKE_SHORTAXE_INSTANCE_WORK_ID_FLOAT_GRAVITY);
    KineticModule::enable_energy(weapon.module_accessor, *WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL);
    let launch_x = speed_x * PostureModule::lr(weapon.module_accessor);
    sv_kinetic_energy!(set_speed, weapon, *WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, launch_x, speed_y);
    MotionModule::change_motion(weapon.module_accessor, Hash40::new("fly"), 0.0, 1.0, false, 0.0, false, false);
    macros::PLAY_SE(weapon, Hash40::new("se_common_swing_09"));
    weapon.fastshift(L2CValue::Ptr(ike_shortaxe_fly_main_loop as *const () as _))
}

unsafe extern "C" fn ike_shortaxe_fly_main_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    // Could've been a substatus
    WorkModule::dec_int(weapon.module_accessor, *WEAPON_INSTANCE_WORK_ID_INT_LIFE);
    let life = WorkModule::get_int(weapon.module_accessor, *WEAPON_INSTANCE_WORK_ID_INT_LIFE);
    if life < 1 {
        ike_shortaxe_vanish(weapon);
        return 0.into();
    }

    // Handle planting
    if WorkModule::is_flag(weapon.module_accessor, WEAPON_IKE_SHORTAXE_INSTANCE_WORK_ID_FLAG_PLANTED) {
        sv_kinetic_energy!(set_speed, weapon, *WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, 0.0, 0.0);
        let planted_frame = SHORTAXE_PLANTED_LIFE - life;
        if planted_frame > 0 && planted_frame % SHORTAXE_PLANTED_REHIT_FRAME == 0 {
            ike_shortaxe_planted_attack(weapon);
        }
        return 0.into();
    }

    let facing = PostureModule::lr(weapon.module_accessor);
    let energy_type = KineticModule::get_energy(weapon.module_accessor, *WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL) as *mut smash::app::KineticEnergy;
    let mut speed_x: f32 = lua_bind::KineticEnergy::get_speed_x(energy_type);
    let mut speed_y: f32 = lua_bind::KineticEnergy::get_speed_y(energy_type);
    let status_frame = weapon.global_table[STATUS_FRAME].get_f32();

    // Air friction
    if speed_x.abs() <= SHORTAXE_BRAKE_X {
        speed_x = 0.0;
    } else {
        speed_x -= speed_x.signum() * SHORTAXE_BRAKE_X;
    }

    // Gravity
    if speed_y.abs() < SHORTAXE_SPEED_MAX_Y {
        speed_y += WorkModule::get_float(weapon.module_accessor, WEAPON_IKE_SHORTAXE_INSTANCE_WORK_ID_FLOAT_GRAVITY);
    }

    // Spin
    let spin = (status_frame * SHORTAXE_ROT_SPEED) % 360.0;
    let rot_z = spin * facing * -1.0;

    // Handle stage collision & plant
    if status_frame > 1.0 {
        let touch_up = GroundModule::is_touch(weapon.module_accessor, *GROUND_TOUCH_FLAG_UP as u32);
        let touch_right = GroundModule::is_touch(weapon.module_accessor, *GROUND_TOUCH_FLAG_RIGHT as u32);
        let touch_left = GroundModule::is_touch(weapon.module_accessor, *GROUND_TOUCH_FLAG_LEFT as u32);
        let touch_floor = GroundModule::is_touch(weapon.module_accessor, *GROUND_TOUCH_FLAG_ALL as u32)
            || StatusModule::situation_kind(weapon.module_accessor) == *SITUATION_KIND_GROUND;
        if touch_up {
            ike_shortaxe_plant(weapon, 90.0);
            return 0.into();
        } else if touch_right || touch_left {
            ike_shortaxe_plant(weapon, if touch_right == (facing == 1.0) { 0.0 } else { 180.0 });
            return 0.into();
        } else if touch_floor {
            ike_shortaxe_plant(weapon, -90.0);
            return 0.into();
        }
    }

    // Set rot
    PostureModule::set_rot(weapon.module_accessor, &Vector3f{ x: 0.0, y: 90.0, z: rot_z }, 0);

    // Set speed
    sv_kinetic_energy!(set_speed, weapon, *WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, speed_x, speed_y);

    0.into()
}

unsafe extern "C" fn ike_shortaxe_fly_end(_weapon: &mut L2CWeaponCommon) -> L2CValue {
    return 0.into();
}

// ACMD
unsafe extern "C" fn ike_shortaxe_game_fly(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::ATTACK(agent, 0, 0, Hash40::new("axe"), 15.0, 74, 75, 0, 50, 3.5, 0.0, 0.0, 0.0, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, false, 4, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_OBJECT);
        macros::ATK_SET_SHIELD_SETOFF_MUL(agent, 0, 1.1);
    }
}

unsafe extern "C" fn ike_shortaxe_effect_fly(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("ike_axe_blur"), Hash40::new("top"), 0, 1, 0, 0, 0, 0, 1.2, true);
    }
}

pub fn install() {
    Agent::new("hilda_shortaxe")
        .status(Pre, SHORTAXE_STATUS_KIND_HELD, ike_shortaxe_held_pre)
        .status(Main, SHORTAXE_STATUS_KIND_HELD, ike_shortaxe_held_main)
        .status(End, SHORTAXE_STATUS_KIND_HELD, ike_shortaxe_held_end)
        .status(Pre, SHORTAXE_STATUS_KIND_FLY, ike_shortaxe_fly_pre)
        .status(Main, SHORTAXE_STATUS_KIND_FLY, ike_shortaxe_fly_main)
        .status(End, SHORTAXE_STATUS_KIND_FLY, ike_shortaxe_fly_end)
        .game_acmd("game_fly", ike_shortaxe_game_fly, Default)
        .effect_acmd("effect_fly", ike_shortaxe_effect_fly, Default)
        .install();
}
