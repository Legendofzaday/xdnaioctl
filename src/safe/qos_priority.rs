use crate::{
    AMDXDNA_QOS_HIGH_PRIORITY, AMDXDNA_QOS_LOW_PRIORITY, AMDXDNA_QOS_NORMAL_PRIORITY,
    AMDXDNA_QOS_REALTIME_PRIORITY,
};

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[repr(u32)]
pub enum QosPriority {
    Low = AMDXDNA_QOS_LOW_PRIORITY,
    #[default]
    Normal = AMDXDNA_QOS_NORMAL_PRIORITY,
    High = AMDXDNA_QOS_HIGH_PRIORITY,
    RealTime = AMDXDNA_QOS_REALTIME_PRIORITY,
}

impl QosPriority {
    const fn rank(self) -> u8 {
        match self {
            Self::Low => 0,
            Self::Normal => 1,
            Self::High => 2,
            Self::RealTime => 3,
        }
    }
}

impl Ord for QosPriority {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.rank().cmp(&other.rank())
    }
}

impl PartialOrd for QosPriority {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl From<u32> for QosPriority {
    #[track_caller]
    fn from(value: u32) -> Self {
        match value {
            AMDXDNA_QOS_LOW_PRIORITY => Self::Low,
            AMDXDNA_QOS_NORMAL_PRIORITY => Self::Normal,
            AMDXDNA_QOS_HIGH_PRIORITY => Self::High,
            AMDXDNA_QOS_REALTIME_PRIORITY => Self::RealTime,
            _ => panic!("invalid QosPriority value: {value}"),
        }
    }
}
