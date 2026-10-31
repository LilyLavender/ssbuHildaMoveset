use super::*;

// call_critical when ATTACK4_CRIT_ZOOM is on
#[skyline::hook(offset = 0xaf9350)]
unsafe fn ike_on_attack(vtable: u64, fighter: *mut smash::app::Fighter, log: u64) -> u64 {
    let boma = (*fighter).battle_object.module_accessor;
    if is_hilda(boma) && WorkModule::is_flag(boma, FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_ATTACK4_CRIT_ZOOM) {
        WorkModule::off_flag(boma, FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_ATTACK4_CRIT_ZOOM);
        call_critical(boma, log, *FIGHTER_KIND_IKE, hash40("param_special_n"), 1, 0, 0, 0, 0);
    }
    call_original!(vtable, fighter, log)
}

#[skyline::from_offset(0x696720)]
fn call_critical(
    module_accessor: *mut BattleObjectModuleAccessor,
    collision_log: u64,
    fighter_kind: i32,
    param_struct: u64,
    unk3: i32,
    unk4: i32,
    unk5: i32,
    unk6: i32,
    unk7: i32
) -> u64;

pub fn install() {
    skyline::install_hooks!(ike_on_attack);
}
