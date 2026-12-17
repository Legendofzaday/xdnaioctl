use crate::{
    POWER_MODE_DEFAULT, POWER_MODE_HIGH, POWER_MODE_LOW, POWER_MODE_MEDIUM, POWER_MODE_TURBO,
};

const _: () = {
    assert!(POWER_MODE_DEFAULT <= u8::MAX as u32);
    assert!(POWER_MODE_LOW <= u8::MAX as u32);
    assert!(POWER_MODE_MEDIUM <= u8::MAX as u32);
    assert!(POWER_MODE_HIGH <= u8::MAX as u32);
    assert!(POWER_MODE_TURBO <= u8::MAX as u32);
};

const POWER_MODE_DEFAULT_U8: u8 = POWER_MODE_DEFAULT as u8;
const POWER_MODE_LOW_U8: u8 = POWER_MODE_LOW as u8;
const POWER_MODE_MEDIUM_U8: u8 = POWER_MODE_MEDIUM as u8;
const POWER_MODE_HIGH_U8: u8 = POWER_MODE_HIGH as u8;
const POWER_MODE_TURBO_U8: u8 = POWER_MODE_TURBO as u8;

#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(u8)]
pub enum PowerPreference {
    #[default]
    Default = POWER_MODE_DEFAULT_U8,
    Low = POWER_MODE_LOW_U8,
    Medium = POWER_MODE_MEDIUM_U8,
    High = POWER_MODE_HIGH_U8,
    Turbo = POWER_MODE_TURBO_U8,
}

impl From<u8> for PowerPreference {
    #[track_caller]
    fn from(value: u8) -> Self {
        match value {
            POWER_MODE_DEFAULT_U8 => Self::Default,
            POWER_MODE_LOW_U8 => Self::Low,
            POWER_MODE_MEDIUM_U8 => Self::Medium,
            POWER_MODE_HIGH_U8 => Self::High,
            POWER_MODE_TURBO_U8 => Self::Turbo,
            _ => panic!("invalid PowerPreference value: {value}"),
        }
    }
}
