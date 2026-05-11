use arm_access_pattern::structures::{GenericDataBlock, Message31, MessageHeader, VolumeHeader};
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

    let mut parsed_bufs: Vec<Message31> = bufs.iter().filter_map(|buffer|{
        let (info, mh) = MessageHeader::from_bytes((&buffer[0..28], 0)).ok()?;
        if mh.message_type != 31 {
            None
        } else {
            let ret = Message31::from_bytes((&buffer[28..], 0));
            if let Ok((info, msg)) = ret {
                Some(msg)
            } else {
                None
            }

        }
    }).collect();

    // let first = bufs.get(1).unwrap();

    // //println!("{:?}", first);
    // let (info,mh_test) = MessageHeader::from_bytes((&first[0..28], 0))?;
    // println!("{mh_test:?}");
    // println!("{info:?}");

    // let (info,m31) = Message31::from_bytes((&first[28..], 0))?;
    // println!("{mh_test:?}");

    // println!("{:?},{:?}", m31.ref_data_pointer,m31.vel_data_pointer);
    // println!("Ref data pointer: {:?}", m31.ref_data_pointer);
    // println!("Ref data pointer: {:?}", m31.ref_data.unwrap().data_name);
    // println!("Vel data pointer: {:?}", m31.vel_data_pointer);
    // println!("Vel data pointer: {:?}", m31.vel_data.unwrap().data_name);
    // println!("Phi data pointer: {:?}", m31.phi_data_pointer);
    // println!("phi data pointer: {:?}", m31.phi_data.unwrap().word_size);
    // println!("SW data pointer: {:?}", m31.sw_data_pointer);
    // println!("SW data pointer: {:?}", m31.sw_data.unwrap().data_name);
    // println!("Rho data pointer: {:?}", m31.rho_data_pointer);

    println!("Parsed bufs: {:?}",parsed_bufs.len());

    parsed_bufs.iter().for_each(|message|{
        println!("====================");
        println!("Elevation Number: {:?}", message.elevation_number);
        println!("Elevation Angle: {:?}", message.elevation_angle);
        println!("Cut Sector: {:?}", message.cut_sector);
        println!("");
        println!("Az. Angle: {:?}", message.azimuth_angle);
        println!("Az. Number: {:?}", message.azimuth_number);
        println!("");
        println!("Block ct.: {:?}", message.block_count);
        println!("====================");

    });


    Ok(())
}

//fn decode_bzip_buffers(f: File) -> Vec<
