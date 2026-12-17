use crate::amdxdna_qos_info;
use crate::safe::qos_priority::QosPriority;
use core::mem::offset_of;

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[repr(C)]
pub struct QosInfo {
    pub gops: u32,
    pub fps: u32,
    pub dma_bandwidth: u32,
    pub latency: u32,
    pub frame_exec_time: u32,
    pub priority: QosPriority,
}

const _: () = {
    assert!(size_of::<QosInfo>() == size_of::<amdxdna_qos_info>());
    assert!(align_of::<QosInfo>() == align_of::<amdxdna_qos_info>());
    assert!(offset_of!(QosInfo, gops) == offset_of!(amdxdna_qos_info, gops));
    assert!(offset_of!(QosInfo, fps) == offset_of!(amdxdna_qos_info, fps));
    assert!(offset_of!(QosInfo, dma_bandwidth) == offset_of!(amdxdna_qos_info, dma_bandwidth));
    assert!(offset_of!(QosInfo, latency) == offset_of!(amdxdna_qos_info, latency));
    assert!(offset_of!(QosInfo, frame_exec_time) == offset_of!(amdxdna_qos_info, frame_exec_time));
    assert!(offset_of!(QosInfo, priority) == offset_of!(amdxdna_qos_info, priority));
};
