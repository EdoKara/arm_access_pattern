use arm_access_pattern::structures::{VolumeHeader, MessageHeader, Message31};
use bzip2::bufread;
use bzip2::read::BzDecoder;
use deku::prelude::*;
use eyre::Result;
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

    let magic = String::from_utf8(crec_buf.get(4..6).unwrap().to_vec())?;

    println!("{:?}", crec_buf.get(4..6));
    println!("{:?}", magic);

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

    let first = bufs.get(1).unwrap();

    //println!("{:?}", first);
    let (info,mh_test) = MessageHeader::from_bytes((&first[0..28], 0))?;
    println!("{mh_test:?}");
    println!("{info:?}");

    let (info,m31) = Message31::from_bytes((&first[28..], 0))?;
    println!("{mh_test:?}");
    println!("{m31:?}");

    Ok(())
}

//fn decode_bzip_buffers(f: File) -> Vec<
