#![no_std]
#![allow(non_camel_case_types, clippy::missing_safety_doc)]
include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

pub mod safe {}
