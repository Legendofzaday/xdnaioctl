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
