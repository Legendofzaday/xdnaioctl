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
    use core::mem::offset_of;

    const fn size_of_field<T, F>(_: fn(&T) -> &F) -> usize {
        size_of::<F>()
    }

    #[test]
    fn test() {
        assert_eq!(size_of::<QosInfo>(), size_of::<amdxdna_qos_info>());
        assert_eq!(align_of::<QosInfo>(), align_of::<amdxdna_qos_info>());
        assert_eq!(
            offset_of!(QosInfo, gops),
            offset_of!(amdxdna_qos_info, gops)
        );
        assert_eq!(offset_of!(QosInfo, fps), offset_of!(amdxdna_qos_info, fps));
        assert_eq!(
            offset_of!(QosInfo, dma_bandwidth),
            offset_of!(amdxdna_qos_info, dma_bandwidth)
        );
        assert_eq!(
            offset_of!(QosInfo, latency),
            offset_of!(amdxdna_qos_info, latency)
        );
        assert_eq!(
            offset_of!(QosInfo, frame_exec_time),
            offset_of!(amdxdna_qos_info, frame_exec_time)
        );
        assert_eq!(
            offset_of!(QosInfo, priority),
            offset_of!(amdxdna_qos_info, priority)
        );
        assert_eq!(
            size_of_field(|s: &QosInfo| &s.gops),
            size_of_field(|s: &amdxdna_qos_info| &s.gops)
        );
        assert_eq!(
            size_of_field(|s: &QosInfo| &s.fps),
            size_of_field(|s: &amdxdna_qos_info| &s.fps)
        );
        assert_eq!(
            size_of_field(|s: &QosInfo| &s.dma_bandwidth),
            size_of_field(|s: &amdxdna_qos_info| &s.dma_bandwidth)
        );
        assert_eq!(
            size_of_field(|s: &QosInfo| &s.latency),
            size_of_field(|s: &amdxdna_qos_info| &s.latency)
        );
        assert_eq!(
            size_of_field(|s: &QosInfo| &s.frame_exec_time),
            size_of_field(|s: &amdxdna_qos_info| &s.frame_exec_time)
        );
        assert_eq!(
            size_of_field(|s: &QosInfo| &s.priority),
            size_of_field(|s: &amdxdna_qos_info| &s.priority)
        );
    }
}
