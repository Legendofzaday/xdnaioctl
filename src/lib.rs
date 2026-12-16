#![no_std]

pub mod raw {
    #![allow(non_camel_case_types, clippy::missing_safety_doc)]
    include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
}

pub mod safe {
    use crate::raw::*;
    use core::marker::PhantomData;

    #[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
    #[repr(u8)]
    pub enum PowerMode {
        #[default]
        Default = POWER_MODE_DEFAULT as u8,
        Low = POWER_MODE_LOW as u8,
        Medium = POWER_MODE_MEDIUM as u8,
        High = POWER_MODE_HIGH as u8,
        Turbo = POWER_MODE_TURBO as u8,
    }

    impl From<PowerMode> for u8 {
        fn from(v: PowerMode) -> Self {
            v as u8
        }
    }

    impl TryFrom<u8> for PowerMode {
        type Error = u8;
        fn try_from(v: u8) -> Result<Self, Self::Error> {
            match v as u32 {
                POWER_MODE_DEFAULT => Ok(Self::Default),
                POWER_MODE_LOW => Ok(Self::Low),
                POWER_MODE_MEDIUM => Ok(Self::Medium),
                POWER_MODE_HIGH => Ok(Self::High),
                POWER_MODE_TURBO => Ok(Self::Turbo),
                _ => Err(v),
            }
        }
    }

    #[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
    #[repr(u32)]
    pub enum Priority {
        Low = AMDXDNA_QOS_LOW_PRIORITY,
        #[default]
        Normal = AMDXDNA_QOS_NORMAL_PRIORITY,
        High = AMDXDNA_QOS_HIGH_PRIORITY,
        Realtime = AMDXDNA_QOS_REALTIME_PRIORITY,
    }

    impl From<Priority> for u32 {
        fn from(v: Priority) -> Self {
            v as u32
        }
    }

    impl TryFrom<u32> for Priority {
        type Error = u32;
        fn try_from(v: u32) -> Result<Self, Self::Error> {
            match v {
                AMDXDNA_QOS_LOW_PRIORITY => Ok(Self::Low),
                AMDXDNA_QOS_NORMAL_PRIORITY => Ok(Self::Normal),
                AMDXDNA_QOS_HIGH_PRIORITY => Ok(Self::High),
                AMDXDNA_QOS_REALTIME_PRIORITY => Ok(Self::Realtime),
                _ => Err(v),
            }
        }
    }

    #[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
    #[repr(C)]
    pub struct QosConfig {
        pub gops: u32,
        pub fps: u32,
        pub dma_bandwidth: u32,
        pub latency: u32,
        pub frame_exec_time: u32,
        pub priority: Priority,
    }

    #[derive(Debug)]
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
        _not_send_sync: PhantomData<*const ()>,
    }

    impl HwCtx {
        pub const fn umq_doorbell(&self) -> u32 {
            self.umq_doorbell
        }

        pub const fn handle(&self) -> u32 {
            self.handle
        }

        pub const fn syncobj_handle(&self) -> u32 {
            self.syncobj_handle
        }
    }
}
