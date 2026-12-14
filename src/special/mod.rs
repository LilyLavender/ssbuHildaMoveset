use super::*;

pub mod specialn;
pub mod specialhi;
pub mod specials;
pub mod speciallw;

pub fn install() {
    specialn::install();
    specialhi::install();
    specials::install();
    speciallw::install();
}