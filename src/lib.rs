#![no_std]

pub mod raw {
    #![allow(non_camel_case_types, clippy::missing_safety_doc)]
    include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
}

pub mod safe {
    use crate::raw::*;
    use libc::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[repr(u8)]
    pub enum PowerMode {
        Default = POWER_MODE_DEFAULT as u8,
        Low = POWER_MODE_LOW as u8,
        Medium = POWER_MODE_MEDIUM as u8,
        High = POWER_MODE_HIGH as u8,
        Turbo = POWER_MODE_TURBO as u8,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[repr(u32)]
    pub enum Priority {
        Low = AMDXDNA_QOS_LOW_PRIORITY,
        Normal = AMDXDNA_QOS_NORMAL_PRIORITY,
        High = AMDXDNA_QOS_HIGH_PRIORITY,
        Realtime = AMDXDNA_QOS_REALTIME_PRIORITY,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[repr(C)]
    pub struct QosConfig {
        pub gops: u32,
        pub fps: u32,
        pub dma_bandwidth: u32,
        pub latency: u32,
        pub frame_exec_time: u32,
        pub priority: Priority,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[repr(C)]
    pub struct HwCtx {
        _ext: u64,
        _ext_flags: u64,
        _qos_p: u64,
        pub umq_bo: u32,
        pub log_buf_bo: u32,
        pub max_opc: u32,
        pub num_tiles: u32,
        pub mem_size: u32,
        umq_doorbell: u32,
        handle: u32,
        syncobj_handle: u32,
    }
}
