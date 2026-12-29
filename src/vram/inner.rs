use crate::common::DataFormat;

pub struct InnerEncodeContext {
    pub format: DataFormat,
    pub bit_depth: i32,
}

pub struct InnerDecodeContext {
    pub data_format: DataFormat,
    pub bit_depth: i32,
}
