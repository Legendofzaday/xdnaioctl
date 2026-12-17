use crate::{
    POWER_MODE_DEFAULT, POWER_MODE_HIGH, POWER_MODE_LOW, POWER_MODE_MEDIUM, POWER_MODE_TURBO,
};

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[repr(u8)]
pub enum PowerPreference {
    #[default]
    Default = POWER_MODE_DEFAULT as u8,
    Low = POWER_MODE_LOW as u8,
    Medium = POWER_MODE_MEDIUM as u8,
    High = POWER_MODE_HIGH as u8,
    Turbo = POWER_MODE_TURBO as u8,
}
