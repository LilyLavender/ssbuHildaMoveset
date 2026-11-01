use super::*;

// Hilda
pub const ATTACK4_ARMOR_DAMAGE: f32 = 20.0;             // Damage smash attack armor can take
pub const ATTACK4_CRIT_DAMAGE_MUL: f32 = 1.25;          // Damage multiplier for smash attacks absorbing a hit
pub const ATTACK4_CHARGE_MAX_FRAME: f32 = 60.0;         // Amount of frames to charge smash attacks for to count as a full charge
pub const ATTACK_S4_CHARGE_TRAVEL_MUL: f32 = 1.0;       // Additional distance to travel at a full charge of fsmash (as a percentage)
pub const SPECIAL_S_LANDING_CUTOFF_FRAME: f32 = 58.0;   // 
pub const AXE_GLOW_HOLD_FRAMES: i32 = 4;                // Frames the axe glow stays on after the last hitbox of a swing

// Shortaxe
pub const SHORTAXE_LIFE: i32 = 120;                 // Life (in flight)
pub const SHORTAXE_THROW_OFFSET_Y: f32 = 4.0;       // Y offset between being held and thrown
pub const SHORTAXE_ARC_STICK_HALF: f32 = 0.3;       // Stick y to use half up / half down arc
pub const SHORTAXE_ARC_STICK_FULL: f32 = 0.75;      // Stick y to use full up / full down arc
pub const SHORTAXE_N_SPEED_X: f32 = 2.4;            // Neutral arc
pub const SHORTAXE_N_SPEED_Y: f32 = 0.4;            
pub const SHORTAXE_N_GRAVITY: f32 = -0.015;         
pub const SHORTAXE_HI_SPEED_X: f32 = 1.7;           // Up arc
pub const SHORTAXE_HI_SPEED_Y: f32 = 1.4;           
pub const SHORTAXE_HI_GRAVITY: f32 = -0.05;         
pub const SHORTAXE_HI_HALF_SPEED_X: f32 = 2.05;     // Half-up arc
pub const SHORTAXE_HI_HALF_SPEED_Y: f32 = 0.9;      
pub const SHORTAXE_HI_HALF_GRAVITY: f32 = -0.027;   
pub const SHORTAXE_LW_SPEED_X: f32 = 1.4;           // Down arc
pub const SHORTAXE_LW_SPEED_Y: f32 = -0.2;          
pub const SHORTAXE_LW_GRAVITY: f32 = -0.01;         
pub const SHORTAXE_LW_HALF_SPEED_X: f32 = 1.9;      // Half-down arc
pub const SHORTAXE_LW_HALF_SPEED_Y: f32 = 0.1;
pub const SHORTAXE_LW_HALF_GRAVITY: f32 = -0.0125;
pub const SHORTAXE_BRAKE_X: f32 = 0.015;            // Air friction x
pub const SHORTAXE_SPEED_MAX_Y: f32 = 2.0;          // Terminal velocity
pub const SHORTAXE_ROT_SPEED: f32 = 33.0;           // Degrees of spin per frame (don't change, matches effect)
pub const SHORTAXE_PLANTED_LIFE: i32 = 180;         // Life (after planted)
pub const SHORTAXE_PLANTED_REHIT_FRAME: i32 = 60;   // Rehit
pub const SHORTAXE_PLANTED_LEAN_MIN: i32 = -5;      // Range of angles (deg) the planted axe can land in
pub const SHORTAXE_PLANTED_LEAN_MAX: i32 = 32;      // ^
pub const SHORTAXE_PLANTED_DAMAGE: f32 = 4.0;       // Planted damage
pub const SHORTAXE_PLANTED_ANGLE: u64 = 80;         // Planted hitbox angle
pub const SHORTAXE_PLANTED_KBG: i32 = 40;           // Planted hitbox knockback growth
pub const SHORTAXE_PLANTED_BKB: i32 = 30;           // Planted hitbox base knockback
pub const SHORTAXE_PLANTED_SIZE: f32 = 3.0;         // Planted hitbox size
pub const SHORTAXE_HELD_GRIP_OFFSET: f32 = 3.0;     // Held axe offset (for moving grip further down)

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