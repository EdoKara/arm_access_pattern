use deku::{ctx, deku_error, prelude::*};
use itertools::Itertools;

#[derive(Debug, PartialEq, DekuRead)]
#[deku(endian = "big")]
pub struct VolumeHeader {
    #[deku(bytes_read = "8", map = "VolumeHeader::map_tape")]
    pub tape: String,
    #[deku(
        seek_from_current = "1",
        bytes_read = "3",
        map = "VolumeHeader::map_tape"
    )]
    pub extension: String,
    #[deku(bytes = 4)]
    pub date: i32,
    #[deku(bytes = 4)]
    pub time: i32,
    #[deku(bytes_read = "4", map = "VolumeHeader::map_tape")]
    pub icao: String,
}

impl VolumeHeader {
    fn map_tape(tape: Vec<u8>) -> std::result::Result<String, DekuError> {
        String::from_utf8(tape)
            .map_err(|e| deku_error!(DekuError::Parse, "Error converting field to utf-8: {e}"))
    }
}

// length: 16+12 = 28 bytes
#[derive(Debug, PartialEq, DekuRead)]
#[deku(endian = "big")]
pub struct MessageHeader {
    // the size of the message in halfwords.
    #[deku(bytes = 2, pad_bytes_before = "12")]
    pub size: i16,
    #[deku(bytes = 1)]
    pub channels: i8,
    // technically this one is an enum, we'll come back to this
    #[deku(bytes = 1)]
    pub message_type: i8,
    #[deku(bytes = 2, endian = "big")]
    pub seq_id: i16,
    #[deku(bytes = 2, endian = "big")]
    pub date: i16,
    #[deku(bytes = 4, endian = "big")]
    pub ms: i32,
    #[deku(bytes = 2, endian = "big")]
    pub segments: i16,
    #[deku(bytes = 2, endian = "big")]
    pub segment_number: i16,
}

//length: 72
#[derive(Debug, PartialEq, DekuRead)]
#[deku(endian = "big")]
pub struct Message31 {
    #[deku(bytes_read = "4", map = "Message31::decode_string")]
    pub id: String,
    #[deku(bytes = 4, endian = "big")]
    pub collect_ms: i32,
    #[deku(bytes = 2, endian = "big")]
    pub collect_date: i16,
    #[deku(bytes = 2, endian = "big")]
    pub azimuth_number: i16,
    #[deku(bytes = 4, endian = "big")]
    pub azimuth_angle: f32,
    #[deku(bytes = 1)]
    pub compress_flag: u8,
    #[deku(bytes = 1)]
    spare_0: i8,
    #[deku(bytes = 2, endian = "big")]
    pub radial_length: i16,
    #[deku(bytes = 1, endian = "big")]
    pub azimuth_resolution: u8,
    #[deku(bytes = 1, endian = "big")]
    pub radial_spacing: u8,
    #[deku(bytes = 1, endian = "big")]
    pub elevation_number: i8,
    #[deku(bytes = 1, endian = "big")]
    pub cut_sector: i8,
    #[deku(bytes = 4, endian = "big")]
    pub elevation_angle: f32,
    #[deku(bytes = 1)]
    pub radial_blanking: u8,
    #[deku(bytes = 1)]
    pub azimuth_mode: u8,
    #[deku(bytes = 2, endian = "big")]
    pub block_count: i16,
    #[deku(bytes = 4, endian = "big")]
    pub volume_data_pointer: u32,
    #[deku(bytes = 4, endian = "big")]
    pub elevation_data_pointer: u32,
    #[deku(bytes = 4, endian = "big")]
    pub radial_data_pointer: u32,
    #[deku(bytes = 4, endian = "big")]
    pub ref_data_pointer: u32,
    #[deku(bytes = 4, endian = "big")]
    pub vel_data_pointer: u32,
    #[deku(bytes = 4, endian = "big")]
    pub sw_data_pointer: u32,
    #[deku(bytes = 4, endian = "big")]
    pub zdr_data_pointer: u32,
    #[deku(bytes = 4, endian = "big")]
    pub phi_data_pointer: u32,
    #[deku(bytes = 4, endian = "big")]
    pub rho_data_pointer: u32,
    #[deku(bytes = 4, endian = "big")]
    pub cfp_data_pointer: u32,
    #[deku(
        seek_from_start = "*volume_data_pointer",
        cond = "volume_data_pointer != &0",
        endian = "big"
    )]
    pub volume_data: Option<VolumeDataBlock>,
    #[deku(
        seek_from_start = "*elevation_data_pointer",
        cond = "elevation_data_pointer != &0",
        endian = "big"
    )]
    pub elevation_data: Option<ElevationDataBlock>,
    #[deku(
        seek_from_start = "*radial_data_pointer",
        cond = "radial_data_pointer != &0",
        endian = "big"
    )]
    pub radial_data: Option<RadialDataBlock>,
    #[deku(
        seek_from_start = "*ref_data_pointer",
        cond = "ref_data_pointer != &0",
        endian = "big"
    )]
    pub ref_data: Option<GenericDataBlock>,
    #[deku(
        seek_from_start = "*vel_data_pointer",
        cond = "vel_data_pointer != &0",
        endian = "big"
    )]
    pub vel_data: Option<GenericDataBlock>,
    #[deku(
        seek_from_start = "*sw_data_pointer",
        cond = "sw_data_pointer != &0",
        endian = "big"
    )]
    pub sw_data: Option<GenericDataBlock>,
    #[deku(
        seek_from_start = "*zdr_data_pointer",
        cond = "zdr_data_pointer != &0",
        endian = "big"
    )]
    pub zdr_data: Option<GenericDataBlock>,
    #[deku(
        seek_from_start = "*phi_data_pointer",
        cond = "phi_data_pointer != &0",
        endian = "big"
    )]
    pub phi_data: Option<GenericDataBlock>,
    #[deku(
        seek_from_start = "*rho_data_pointer",
        cond = "rho_data_pointer != &0",
        endian = "big"
    )]
    pub rho_data: Option<GenericDataBlock>,
    #[deku(
        seek_from_start = "*cfp_data_pointer",
        cond = "cfp_data_pointer != &0",
        endian = "big"
    )]
    pub cfp_data: Option<GenericDataBlock>,
}

impl Message31 {
    fn decode_string(fld: Vec<u8>) -> std::result::Result<String, DekuError> {
        String::from_utf8(fld)
            .map_err(|e| deku_error!(DekuError::Parse, "Error converting field to utf-8: {e}"))
    }
}

//44 bytes
#[derive(Debug, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian")]
pub struct VolumeDataBlock {
    #[deku(bytes_read = "1", map = "VolumeDataBlock::decode_string")]
    pub block_type: String,
    #[deku(bytes_read = "3", map = "VolumeDataBlock::decode_string")]
    pub data_name: String,
    #[deku(bytes = 2, endian = "big")]
    pub lrtup: u16,
    #[deku(bytes = 1)]
    pub version_major: u8,
    #[deku(bytes = 1)]
    pub version_minor: u8,
    #[deku(bytes = 4, endian = "big")]
    pub latitude: f32,
    #[deku(bytes = 4, endian = "big")]
    pub longitude: f32,
    #[deku(bytes = 2, endian = "big")]
    pub height: i16,
    #[deku(bytes = 2, endian = "big")]
    pub feedhorn_height: i16,
    #[deku(bytes = 4, endian = "big")]
    pub refl_calib: f32,
    #[deku(bytes = 4, endian = "big")]
    pub power_h: f32,
    #[deku(bytes = 4, endian = "big")]
    pub power_v: f32,
    #[deku(bytes = 4, endian = "big")]
    pub diff_refl_calib: f32,
    #[deku(bytes = 4, endian = "big")]
    pub init_phase: f32,
    #[deku(bytes = 2, endian = "big")]
    pub vcp: u16,
    #[deku(bytes_read = "2")]
    spare: Vec<u8>,
}

impl VolumeDataBlock {
    fn decode_string(fld: Vec<u8>) -> std::result::Result<String, DekuError> {
        String::from_utf8(fld)
            .map_err(|e| deku_error!(DekuError::Parse, "Error converting field to utf-8: {e}"))
    }
}

#[derive(Debug, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian")]
pub struct ElevationDataBlock {
    #[deku(bytes_read = "1", map = "ElevationDataBlock::decode_string")]
    pub block_type: String,
    #[deku(bytes_read = "3", map = "ElevationDataBlock::decode_string")]
    pub data_name: String,
    #[deku(bytes = 2, endian = "big")]
    pub lrtup: i16,
    #[deku(bytes = 2, endian = "big")]
    pub atmos: i16,
    #[deku(bytes = 4, endian = "big")]
    pub ref_calib: f32,
}

impl ElevationDataBlock {
    fn decode_string(fld: Vec<u8>) -> std::result::Result<String, DekuError> {
        String::from_utf8(fld)
            .map_err(|e| deku_error!(DekuError::Parse, "Error converting field to utf-8: {e}"))
    }
}

#[derive(Debug, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian")]
pub struct RadialDataBlock {
    #[deku(bytes_read = "1", map = "RadialDataBlock::decode_string")]
    pub block_type: String,
    #[deku(bytes_read = "3", map = "RadialDataBlock::decode_string")]
    pub data_name: String,
    #[deku(bytes = 2, endian = "big")]
    pub lrtup: u16,
    #[deku(bytes = 2, endian = "big")]
    pub unambig_range: i16,
    #[deku(bytes = 4, endian = "big")]
    pub noise_h: f32,
    #[deku(bytes = 4, endian = "big")]
    pub noise_v: f32,
    #[deku(bytes = 2, endian = "big")]
    pub nyquist_vel: i16,
    #[deku(bytes_read = "2")]
    spare: Vec<u8>,
}

impl RadialDataBlock {
    fn decode_string(fld: Vec<u8>) -> std::result::Result<String, DekuError> {
        String::from_utf8(fld)
            .map_err(|e| deku_error!(DekuError::Parse, "Error converting field to utf-8: {e}"))
    }
}

#[derive(Debug, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian")]
pub struct GenericDataBlock {
    #[deku(bytes_read = "1", map = "GenericDataBlock::decode_string")]
    pub block_type: String,
    #[deku(bytes_read = "3", map = "GenericDataBlock::decode_string")]
    pub data_name: String,
    #[deku(bytes = 4)]
    pub reserved: u32,
    #[deku(bytes = 2, endian = "big")]
    pub ngates: u16,
    #[deku(bytes = 2, endian = "big")]
    pub first_gate: i16,
    #[deku(bytes = 2, endian = "big")]
    pub gate_spacing: i16,
    #[deku(bytes = 2, endian = "big")]
    pub thresh: i16,
    #[deku(bytes = 2, endian = "big")]
    pub snr_thresh: i16,
    #[deku(bytes = 1)]
    pub flags: u8,
    #[deku(bytes = 1)]
    pub word_size: u8,
    #[deku(bytes = 4, endian = "big")]
    pub scale: f32,
    #[deku(bytes = 4, endian = "big")]
    pub offset: f32,
    #[deku(
        reader = "GenericDataBlock::read_field(*ngates as usize * (*word_size as usize / 8_usize), *word_size, *offset, *scale, deku::reader)"
    )]
    pub data: Vec<f32>,
}

impl GenericDataBlock {
    fn decode_string(fld: Vec<u8>) -> std::result::Result<String, DekuError> {
        String::from_utf8(fld)
            .map_err(|e| deku_error!(DekuError::Parse, "Error converrting field to utf-8: {e}"))
    }

    fn read_field<R: std::io::Read + std::io::Seek>(
        nbytes: usize,
        word_size: u8,
        offset: f32,
        scale: f32,
        reader: &mut deku::reader::Reader<R>,
    ) -> Result<Vec<f32>, DekuError> {
        let vec: Vec<u8> = Vec::from_reader_with_ctx(reader, ctx::ReadExact(nbytes))?;
        let floatvec: std::result::Result<Vec<f32>, DekuError> = match word_size {
            8 => Ok(vec
                .to_owned()
                .chunks_exact_mut(4)
                .map(|chunk| {
                    if let Some(arr) = chunk.iter().cloned().collect_array::<4>() {
                        (f32::from_be_bytes(arr) - offset) / scale
                    } else {
                        f32::NAN
                    }
                })
                .collect()),
            // convert from Vec<u8> to Vec<u16> first, then convert the u16s to floats using the
            // scale + offset
            16 => Ok(vec
                .to_owned()
                .chunks_exact_mut(2)
                .map(|chunk| {
                    if let Some(arr) = chunk.iter().cloned().collect_array::<2>() {
                        let val = u16::from_be_bytes([chunk[0], chunk[1]]);
                        //let low = u16::from_be_bytes([chunk[2], chunk[3]]) as u32;
                        ((val as f32) - offset) / scale
                    } else {
                        f32::default()
                    }
                })
                .collect()),
            _ => Err(deku_error!(
                DekuError::Parse,
                "Cannot Parse word width specified",
                "{}",
                word_size
            )),
        };
        floatvec
    }
}
