#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(unused)]
include!(concat!(env!("OUT_DIR"), "/ffmpeg_vram_ffi.rs"));

use crate::{
    common::DataFormat::*,
    vram::inner::{InnerDecodeContext, InnerEncodeContext},
};

pub fn possible_support_encoders() -> Vec<InnerEncodeContext> {
    vec![
        InnerEncodeContext {
            format: H264,
            bit_depth: 8,
        },
        InnerEncodeContext {
            format: H265,
            bit_depth: 8,
        },
        InnerEncodeContext {
            format: H265,
            bit_depth: 10,
        },
        InnerEncodeContext {
            format: AV1,
            bit_depth: 8,
        },
        InnerEncodeContext {
            format: AV1,
            bit_depth: 10,
        },
    ]
}

pub fn possible_support_decoders() -> Vec<InnerDecodeContext> {
    vec![
        InnerDecodeContext {
            data_format: H264,
            bit_depth: 8,
        },
        InnerDecodeContext {
            data_format: H265,
            bit_depth: 8,
        },
        InnerDecodeContext {
            data_format: H265,
            bit_depth: 10,
        },
        InnerDecodeContext {
            data_format: AV1,
            bit_depth: 8,
        },
        InnerDecodeContext {
            data_format: AV1,
            bit_depth: 10,
        },
    ]
}
