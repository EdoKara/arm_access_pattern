use arm_access_pattern::structures::{GenericDataBlock, Message31, MessageHeader, VolumeHeader};
use bzip2::bufread;
use bzip2::read::BzDecoder;
use deku::prelude::*;
use eyre::Result;
use rayon::prelude::*;
use std::fs::File;
use std::io::{BufRead, Read, Seek};

fn main() -> Result<()> {
    let mut f = File::open("./test")?;

    let mut buf = [0_u8; 24];
    f.read_exact(&mut buf)?;

    let res = VolumeHeader::from_bytes((&buf, 0))?;

    let (_remainder, mut val) = res;

    println!("{:?}", val);

    let mut crec_buf = [0_u8; arm_access_pattern::COMPRESSION_RECORD_SIZE];

    f.read_exact(&mut crec_buf)?;

    // seek to the start of the bzip records
    f.seek(std::io::SeekFrom::Start(28))?;

    let mut position_state: u64 = 28;
    let file_len = f.metadata()?.len();

    let mut bufs: Vec<Vec<u8>> = Vec::new();

    // now decode them
    loop {
        let mut opbuf: Vec<u8> = Vec::new();
        let mut decoder = BzDecoder::new(&f);
        decoder.read_to_end(&mut opbuf)?;
        bufs.push(opbuf);

        position_state += decoder.total_in();
        position_state += 4; // add control word size;

        f.seek(std::io::SeekFrom::Start(position_state))?;

        if position_state >= file_len {
            break;
        }
    }

    // in this we're skipping the first entry because that's the
    // metadata record and that has to be handled in a different way
    // because of how it's formatted.
    let mut flattened_vecs: Vec<(MessageHeader, Message31)> = bufs
        .into_par_iter()
        .skip(1)
        .map(|b| parse_buffer(b.as_slice()))
        .filter(|val| val.is_ok())
        .flatten()
        .flatten()
        .flatten()
        .collect();

    flattened_vecs.sort_unstable_by_key(|val| (val.1.elevation_number, val.1.azimuth_number));

    flattened_vecs.iter().for_each(|pair| {
        println!(
            "Elevation (ϕ): {}, {}\n Azimuth (θ) {}, {}",
            pair.1.elevation_number,
            pair.1.elevation_angle,
            pair.1.azimuth_number,
            pair.1.azimuth_angle
        );
    });

    // TODO:
    // next order of business is sorting the
    // message 31 buffers and constructing unified
    // layer views of them for actual consumption.
    Ok(())
}

/// this function is meant to parse all bytes
/// remaining in a buffer instead of just
/// grabbing the first message 31 and calling it a day. I realized I was probably
/// dumping some blocks by doing that before.
/// The structure of a single buffer is
/// header-> buf, header-> buf to the end of the file.
fn parse_buffer(buffer: &[u8]) -> Result<Vec<Option<(MessageHeader, Message31)>>> {
    let mut message_vector: Vec<Option<(MessageHeader, Message31)>> = Vec::new();

    let mut current_offset = 0;
    let mut remaining_bytes = buffer;
    while !remaining_bytes.is_empty() {
        // we always parse this so we should use the remainder buf as our starting
        // point for the next steps
        let ((rem, offset), header) = MessageHeader::from_bytes((remaining_bytes, 0))?;

        // we want to skip the whole buffer, which is the len of
        // the message header itself + the length of the message (converted from halfwords to bytes)
        // in this case, a halfword = 2 bytes
        // TODO: if this is the first buffer we have a different operation.
        // maybe that could actually be a different strategy since we know it's _always_ first.
        if header.message_type != 31 {
            message_vector.push(None);

            let block_size = header.size as usize * 2;
            let (_, buf) = rem.split_at(block_size);
            current_offset = offset;
            remaining_bytes = buf;
        } else {
            let ((rem, offset), message) = Message31::from_bytes((rem, current_offset))?;
            message_vector.push(Some((header, message)));
            current_offset = offset;
            remaining_bytes = rem;
        }
    }
    Ok(message_vector)
}
