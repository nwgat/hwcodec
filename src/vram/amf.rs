#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(unused)]
include!(concat!(env!("OUT_DIR"), "/amf_ffi.rs"));

use crate::{
    common::DataFormat::*,
    vram::inner::{DecodeCalls, EncodeCalls, InnerDecodeContext, InnerEncodeContext},
};

pub fn encode_calls() -> EncodeCalls {
    EncodeCalls {
        new: amf_new_encoder,
        new_ex: Some(amf_new_encoder_ex),
        encode: amf_encode,
        destroy: amf_destroy_encoder,
        test: amf_test_encode,
        test_ex: Some(amf_test_encode_ex),
        set_bitrate: amf_set_bitrate,
        set_framerate: amf_set_framerate,
    }
}

pub fn decode_calls() -> DecodeCalls {
    DecodeCalls {
        new: amf_new_decoder,
        new_ex: Some(amf_new_decoder_ex),
        decode: amf_decode,
        destroy: amf_destroy_decoder,
        test: amf_test_decode,
        test_ex: Some(amf_test_decode_ex),
    }
}

// to-do: hardware ability
pub fn possible_support_encoders() -> Vec<InnerEncodeContext> {
    if unsafe { amf_driver_support() } != 0 {
        return vec![];
    }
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
    if unsafe { amf_driver_support() } != 0 {
        return vec![];
    }
    // https://github.com/GPUOpen-LibrariesAndSDKs/AMF/issues/432#issuecomment-1873141122
    vec![
        InnerDecodeContext {
            data_format: H264,
            bit_depth: 8,
        },
        InnerDecodeContext {
            data_format: H265,
            bit_depth: 10,
        },
        InnerDecodeContext {
            data_format: AV1,
            bit_depth: 10,
        },
    ]
}
