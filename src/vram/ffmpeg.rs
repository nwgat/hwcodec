#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(unused)]
include!(concat!(env!("OUT_DIR"), "/ffmpeg_vram_ffi.rs"));

use crate::{
    common::DataFormat::*,
    vram::inner::{DecodeCalls, EncodeCalls, InnerDecodeContext, InnerEncodeContext},
};

pub fn encode_calls() -> EncodeCalls {
    EncodeCalls {
        new: ffmpeg_vram_new_encoder,
        new_ex: Some(ffmpeg_vram_new_encoder_ex),
        encode: ffmpeg_vram_encode,
        destroy: ffmpeg_vram_destroy_encoder,
        test: ffmpeg_vram_test_encode,
        test_ex: Some(ffmpeg_vram_test_encode_ex),
        set_bitrate: ffmpeg_vram_set_bitrate,
        set_framerate: ffmpeg_vram_set_framerate,
    }
}

pub fn decode_calls() -> DecodeCalls {
    DecodeCalls {
        new: ffmpeg_vram_new_decoder,
        new_ex: Some(ffmpeg_vram_new_decoder_ex),
        decode: ffmpeg_vram_decode,
        destroy: ffmpeg_vram_destroy_decoder,
        test: ffmpeg_vram_test_decode,
        test_ex: Some(ffmpeg_vram_test_decode_ex),
    }
}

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
