use super::*;

// Hilda
pub const ATTACK4_ARMOR_DAMAGE: f32 = 20.0;             // Damage smash attack armor can take
pub const ATTACK4_CRIT_DAMAGE_MUL: f32 = 1.25;          // Damage multiplier for smash attacks absorbing a hit
pub const ATTACK4_CHARGE_MAX_FRAME: f32 = 60.0;         // Amount of frames to charge smash attacks for to count as a full charge
pub const ATTACK_S4_CHARGE_TRAVEL_MUL: f32 = 1.0;       // Additional distance to travel at a full charge of fsmash (as a percentage)
pub const SPECIAL_S_LANDING_CUTOFF_FRAME: f32 = 58.0;   // 

// Shortaxe
pub const SPECIAL_S_SHORTAXE_COOLDOWN: i32 = 180;   // Shortaxe cooldown frames
pub const SHORTAXE_LIFE: i32 = 120;                 // Life
pub const SHORTAXE_SPEED_X: f32 = 2.4;              // Initial speed x
pub const SHORTAXE_BRAKE_X: f32 = 0.02;             // Air friction x
pub const SHORTAXE_SPEED_Y: f32 = 1.2;              // Initial speed y
pub const SHORTAXE_SPEED_Y_STICK_MUL: f32 = 0.5;    // Extra speed y from stick: (stick_y * this) + SHORTAXE_SPEED_Y
pub const SHORTAXE_ACCEL_Y: f32 = -0.04;            // Gravity
pub const SHORTAXE_SPEED_MAX_Y: f32 = 2.0;          // Terminal velocity
pub const SHORTAXE_ROT_SPEED: f32 = 30.0;           // Degrees of spin per frame

// Params
pub const PARAM_WALK_ACCEL_MUL: f32 = 0.21;
pub const PARAM_WALK_ACCEL_ADD: f32 = 0.105;
pub const PARAM_WALK_SPEED_MAX: f32 = 0.95;
pub const PARAM_GROUND_BRAKE: f32 = 0.102;
pub const PARAM_RUN_ACCEL_MUL: f32 = 0.165;
pub const PARAM_RUN_ACCEL_ADD: f32 = 0.044;
pub const PARAM_RUN_SPEED_MAX: f32 = 1.47;
pub const PARAM_DASH_SPEED: f32 = 1.85;
pub const PARAM_JUMP_INITIAL_Y: f32 = 15.4;
pub const PARAM_JUMP_Y: f32 = 28.0;
pub const PARAM_MINI_JUMP_Y: f32 = 15.0;
pub const PARAM_JUMP_AERIAL_Y: f32 = 29.0;
pub const PARAM_JUMP_SPEED_X_MUL: f32 = 0.9;
pub const PARAM_JUMP_SPEED_X_MAX: f32 = 1.2;
pub const PARAM_LANDING_ATTACK_AIR_FRAME_N: f32 = 9.0;
pub const PARAM_LANDING_ATTACK_AIR_FRAME_F: f32 = 13.0;
pub const PARAM_LANDING_ATTACK_AIR_FRAME_B: f32 = 11.0;
pub const PARAM_LANDING_ATTACK_AIR_FRAME_HI: f32 = 10.0;
pub const PARAM_LANDING_ATTACK_AIR_FRAME_LW: f32 = 28.0;
pub const PARAM_WEIGHT: f32 = 97.0;