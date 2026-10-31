use super::*;

unsafe extern "C" fn ike_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;

    // Shortaxe cooldown
    let shortaxe_cooldown = WorkModule::get_int(boma, FIGHTER_IKE_INSTANCE_WORK_ID_INT_SHORTAXE_COOLDOWN);
    if shortaxe_cooldown > 0 {
        WorkModule::dec_int(boma, FIGHTER_IKE_INSTANCE_WORK_ID_INT_SHORTAXE_COOLDOWN);
    }

    // Handle charging smash attacks
    let status_kind = StatusModule::status_kind(boma);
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
    if !is_smash_start && !is_smash_hold && !is_smash_attack {
        if AttackModule::is_critical_attack(boma) {
            AttackModule::set_is_critical_attack(boma, false);
        }
        if WorkModule::is_flag(boma, FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_ATTACK4_CRIT_ZOOM) {
            WorkModule::off_flag(boma, FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_ATTACK4_CRIT_ZOOM);
        }
    }
}

pub fn install() {
    Agent::new("ike")
        .set_costume(marked_costumes())
        .on_line(Main, ike_frame)
        .install();
}
