use super::*;

unsafe extern "C" fn ike_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let status_kind = StatusModule::status_kind(boma);

    finalsmash::ike_final_hit_check(fighter);

    // Hide Freikugel during shield and special fall
    let is_guard = [
        *FIGHTER_STATUS_KIND_GUARD_ON, *FIGHTER_STATUS_KIND_GUARD, *FIGHTER_STATUS_KIND_GUARD_OFF, *FIGHTER_STATUS_KIND_GUARD_DAMAGE,
        *FIGHTER_STATUS_KIND_FALL_SPECIAL, *FIGHTER_STATUS_KIND_LANDING_FALL_SPECIAL,
    ].contains(&status_kind);
    let hidden_for_guard = WorkModule::is_flag(boma, FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_SWORD_HIDDEN_GUARD);
    if is_guard && !hidden_for_guard {
        VisibilityModule::set_int64(boma, hash40("sword"), hash40("sword_hide"));
        WorkModule::on_flag(boma, FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_SWORD_HIDDEN_GUARD);
    } else if !is_guard && hidden_for_guard {
        VisibilityModule::set_int64(boma, hash40("sword"), hash40("sword_normal"));
        WorkModule::off_flag(boma, FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_SWORD_HIDDEN_GUARD);
    }

    // Handle axe glow
    let is_swing = [
        *FIGHTER_STATUS_KIND_ATTACK, *FIGHTER_STATUS_KIND_ATTACK_100, *FIGHTER_STATUS_KIND_ATTACK_DASH,
        *FIGHTER_STATUS_KIND_ATTACK_S3, *FIGHTER_STATUS_KIND_ATTACK_HI3, *FIGHTER_STATUS_KIND_ATTACK_LW3,
        *FIGHTER_STATUS_KIND_ATTACK_S4_START, *FIGHTER_STATUS_KIND_ATTACK_S4_HOLD, *FIGHTER_STATUS_KIND_ATTACK_S4,
        *FIGHTER_STATUS_KIND_ATTACK_HI4_START, *FIGHTER_STATUS_KIND_ATTACK_HI4_HOLD, *FIGHTER_STATUS_KIND_ATTACK_HI4,
        *FIGHTER_STATUS_KIND_ATTACK_LW4_START, *FIGHTER_STATUS_KIND_ATTACK_LW4_HOLD, *FIGHTER_STATUS_KIND_ATTACK_LW4,
        *FIGHTER_STATUS_KIND_ATTACK_AIR, *FIGHTER_STATUS_KIND_SPECIAL_N, *FIGHTER_STATUS_KIND_SPECIAL_HI, *FIGHTER_IKE_STATUS_KIND_SPECIAL_HI_2, *FIGHTER_STATUS_KIND_SPECIAL_LW,
    ].contains(&status_kind);
    let mut glow = false;
    if is_swing {
        // Reset on new attack
        if fighter.global_table[STATUS_FRAME].get_f32() == 0.0 {
            WorkModule::off_flag(boma, FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_AXE_GLOW_HIT_SEEN);
            WorkModule::set_int(boma, 0, FIGHTER_IKE_INSTANCE_WORK_ID_INT_AXE_GLOW_HOLD);
        }
        // Spawn new mesh
        if AttackModule::is_attack_occur(boma) {
            WorkModule::on_flag(boma, FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_AXE_GLOW_HIT_SEEN);
            WorkModule::set_int(boma, AXE_GLOW_HOLD_FRAMES, FIGHTER_IKE_INSTANCE_WORK_ID_INT_AXE_GLOW_HOLD);
            glow = true;
        } else if !WorkModule::is_flag(boma, FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_AXE_GLOW_HIT_SEEN) {
            glow = true;
        } else if WorkModule::get_int(boma, FIGHTER_IKE_INSTANCE_WORK_ID_INT_AXE_GLOW_HOLD) > 0 {
            WorkModule::dec_int(boma, FIGHTER_IKE_INSTANCE_WORK_ID_INT_AXE_GLOW_HOLD);
            glow = true;
        }
    } else {
        WorkModule::off_flag(boma, FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_AXE_GLOW_HIT_SEEN);
        WorkModule::set_int(boma, 0, FIGHTER_IKE_INSTANCE_WORK_ID_INT_AXE_GLOW_HOLD);
    }
    let is_final = [*FIGHTER_STATUS_KIND_FINAL, *FIGHTER_IKE_STATUS_KIND_FINAL_HIT].contains(&status_kind);
    ModelModule::set_mesh_visibility(boma, Hash40::new("ike_axeglow"), glow || is_final);

    // Handle charging smash attacks
    let is_smash_start = [*FIGHTER_STATUS_KIND_ATTACK_S4_START, *FIGHTER_STATUS_KIND_ATTACK_HI4_START, *FIGHTER_STATUS_KIND_ATTACK_LW4_START].contains(&status_kind);
    let is_smash_hold = [*FIGHTER_STATUS_KIND_ATTACK_S4_HOLD, *FIGHTER_STATUS_KIND_ATTACK_HI4_HOLD, *FIGHTER_STATUS_KIND_ATTACK_LW4_HOLD].contains(&status_kind);
    let is_smash_attack = [*FIGHTER_STATUS_KIND_ATTACK_S4, *FIGHTER_STATUS_KIND_ATTACK_HI4, *FIGHTER_STATUS_KIND_ATTACK_LW4].contains(&status_kind);
    if is_smash_start {
        WorkModule::set_int(boma, 0, FIGHTER_IKE_INSTANCE_WORK_ID_INT_SMASH_CHARGE_FRAME);
    } else if is_smash_hold {
        WorkModule::inc_int(boma, FIGHTER_IKE_INSTANCE_WORK_ID_INT_SMASH_CHARGE_FRAME);
        damage!(fighter, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_DAMAGE_POWER, ATTACK4_ARMOR_DAMAGE);
    }

    // Fsmash travel farther the longer it's charged
    let kinetic_motion = std::mem::transmute::<u64, &mut smash::app::FighterKineticEnergyMotion>(KineticModule::get_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_MOTION));
    let speed_mul = if status_kind == *FIGHTER_STATUS_KIND_ATTACK_S4 {
        let charge = (WorkModule::get_int(boma, FIGHTER_IKE_INSTANCE_WORK_ID_INT_SMASH_CHARGE_FRAME) as f32 / ATTACK4_CHARGE_MAX_FRAME).min(1.0);
        1.0 + charge * ATTACK_S4_CHARGE_TRAVEL_MUL
    } else {
        1.0
    };
    smash::app::lua_bind::FighterKineticEnergyMotion::set_speed_mul(kinetic_motion, speed_mul);

    // Cancel zoom at end of smash attack
    if !is_smash_start && !is_smash_hold && !is_smash_attack && !is_final {
        if AttackModule::is_critical_attack(boma) {
            AttackModule::set_is_critical_attack(boma, false);
        }
        if WorkModule::is_flag(boma, FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_ATTACK4_CRIT_ZOOM) {
            WorkModule::off_flag(boma, FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_ATTACK4_CRIT_ZOOM);
        }
    }
}

// Tilt model to avoid jittering
unsafe extern "C" fn ike_tilt(fighter: &mut L2CFighterCommon) {
    if special::specialhi::ike_lightning_is_rushing(fighter) {
        special::specialhi::ike_lightning_apply_tilt(fighter.module_accessor);
    }
}

pub fn install() {
    Agent::new("ike")
        .set_costume(marked_costumes())
        .on_line(Main, ike_frame)
        .on_line(Exec, ike_tilt)
        .on_line(ExecStop, ike_tilt)
        .install();
}
