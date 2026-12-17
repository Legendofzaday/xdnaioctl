use crate::safe::qos_priority::QosPriority;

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::amdxdna_qos_info;
    use core::mem::{align_of, offset_of, size_of, size_of_val};

    #[test]
    fn test() {
        assert_eq!(
            size_of::<QosInfo>(),
            size_of::<amdxdna_qos_info>(),
            "QosInfo size mismatch."
        );
        assert_eq!(
            align_of::<QosInfo>(),
            align_of::<amdxdna_qos_info>(),
            "QosInfo align mismatch."
        );
        assert_eq!(
            offset_of!(QosInfo, gops),
            offset_of!(amdxdna_qos_info, gops),
            "QosInfo::gops offset mismatch."
        );
        assert_eq!(
            offset_of!(QosInfo, fps),
            offset_of!(amdxdna_qos_info, fps),
            "QosInfo::fps offset mismatch."
        );
        assert_eq!(
            offset_of!(QosInfo, dma_bandwidth),
            offset_of!(amdxdna_qos_info, dma_bandwidth),
            "QosInfo::dma_bandwidth offset mismatch."
        );
        assert_eq!(
            offset_of!(QosInfo, latency),
            offset_of!(amdxdna_qos_info, latency),
            "QosInfo::latency offset mismatch."
        );
        assert_eq!(
            offset_of!(QosInfo, frame_exec_time),
            offset_of!(amdxdna_qos_info, frame_exec_time),
            "QosInfo::frame_exec_time offset mismatch."
        );
        assert_eq!(
            offset_of!(QosInfo, priority),
            offset_of!(amdxdna_qos_info, priority),
            "QosInfo::priority offset mismatch."
        );
        let rust_s = QosInfo::default();
        let c_s = amdxdna_qos_info::default();
        assert_eq!(
            size_of_val(&rust_s.gops),
            size_of_val(&c_s.gops),
            "QosInfo::gops size mismatch."
        );
        assert_eq!(
            size_of_val(&rust_s.fps),
            size_of_val(&c_s.fps),
            "QosInfo::fps size mismatch."
        );
        assert_eq!(
            size_of_val(&rust_s.dma_bandwidth),
            size_of_val(&c_s.dma_bandwidth),
            "QosInfo::dma_bandwidth size mismatch."
        );
        assert_eq!(
            size_of_val(&rust_s.latency),
            size_of_val(&c_s.latency),
            "QosInfo::latency size mismatch."
        );
        assert_eq!(
            size_of_val(&rust_s.frame_exec_time),
            size_of_val(&c_s.frame_exec_time),
            "QosInfo::frame_exec_time size mismatch."
        );
        assert_eq!(
            size_of_val(&rust_s.priority),
            size_of_val(&c_s.priority),
            "QosInfo::priority size mismatch."
        );
    }
}
