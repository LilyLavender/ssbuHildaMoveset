use super::*;

// Hilda
pub const AXE_GLOW_HOLD_FRAMES: i32 = 4;    // Frames the axe glow stays on after the last hitbox of a swing
// Smashes
pub const ATTACK4_ARMOR_DAMAGE: f32 = 20.0;         // Damage smash attack armor can take
pub const ATTACK4_CRIT_DAMAGE_MUL: f32 = 1.25;      // Damage multiplier for smash attacks absorbing a hit
pub const ATTACK4_CHARGE_MAX_FRAME: f32 = 60.0;     // Amount of frames to charge smash attacks for to count as a full charge
pub const ATTACK_S4_CHARGE_TRAVEL_MUL: f32 = 1.0;   // Additional distance to travel at a full charge of fsmash (as a percentage)
// Special s
pub const SPECIAL_S_LANDING_CUTOFF_FRAME: f32 = 58.0;   // 
// Special hi
pub const LIGHTNING_CHARGE_POSE_FRAME: f32 = 5.0;       // Motion frame of up b to freeze the charge on
pub const LIGHTNING_CHARGE_MIN_FRAME: i32 = 10;         // Frame range to start up b after charging
pub const LIGHTNING_CHARGE_MAX_FRAME: i32 = 45;         // ^
pub const LIGHTNING_CHARGE_HOVER_FRAME: i32 = 20;       // Frames to hold still in the air for before falling
pub const LIGHTNING_CHARGE_FALL_ACCEL: f32 = 0.05;      // Gravity during fall
pub const LIGHTNING_CHARGE_FALL_SPEED: f32 = 0.3;       // Terminal velocity of the fall
pub const LIGHTNING_CENTER_OFFSET_Y: f32 = 7.0;         // Center while charging
pub const LIGHTNING_TICK_START: i32 = 6;                // Frame to start pulling
pub const LIGHTNING_TICK_INTERVAL: i32 = 8;             // Frames between pulls
pub const LIGHTNING_AIM_DEADZONE: f32 = 0.3;            // Stick deadzone to not count towards rush
pub const LIGHTNING_AIM_TURN_MARGIN: f32 = 10.0;        // Degrees past straight up/down to turn around at the start of rush
pub const LIGHTNING_ARROW_RADIUS: f32 = 9.0;            // Distance arrow is offset from the center
pub const LIGHTNING_ARROW_SCALE: f32 = 0.8;             // Scale of arrow
pub const LIGHTNING_ARROW_SCALE_X: f32 = 0.7;           // Scale x of arrow
pub const LIGHTNING_ARROW_SCALE_Y: f32 = 1.0;           // Scale y of arrow
pub const LIGHTNING_ARROW_ROT_OFFSET: f32 = -90.0;      // Offset of rotation for arrow
pub const LIGHTNING_RUSH_SPEED: f32 = 3.6;              // Speed of rush
pub const LIGHTNING_RUSH_FRAMES_MIN: i32 = 8;           // Frames of rush at min charge
pub const LIGHTNING_RUSH_FRAMES: i32 = 16;              // Frames of rush at max charge
pub const LIGHTNING_RUSH_END_SPEED_MUL: f32 = 0.6;      // Pct of speed that gets transferred to special fall
pub const LIGHTNING_COAST_FRAMES: i32 = 12;             // Frames to use the physics of rush for during special fall
pub const LIGHTNING_RUSH_DAMAGE_MIN: f32 = 9.5;         // Damage of rush at min charge
pub const LIGHTNING_RUSH_DAMAGE: f32 = 13.0;            // Damage of rush at maxcharge
pub const LIGHTNING_RUSH_KBG: i32 = 80;                 // Rush hit knockback growth
pub const LIGHTNING_RUSH_BKB: i32 = 60;                 // Rush hit base knockback
pub const LIGHTNING_SPIKE_ANGLE: f32 = 30.0;            // Degrees below horizontal to count as a spike
pub const LIGHTNING_SPIKE_DAMAGE_MUL: f32 = 0.85;       // Spike damage multiplier
pub const LIGHTNING_SPIKE_KB_MUL: f32 = 0.8;            // Spike knockback multiplier
// Final Smash
pub const FINAL_SLAM_END_FRAME: f32 = 40.0;     // Motion frame of slam fs ends on
pub const FINAL_WAVE_STEP_HEIGHT: f32 = 15.0;   // Max height shockwave is allowed to step to
pub const FINAL_WAVE_AIR_DROP: f32 = 60.0;      // Distance below aerial final smash to place shockwave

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