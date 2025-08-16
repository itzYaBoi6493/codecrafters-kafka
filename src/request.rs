use std::io::Error;

use byteorder::{BigEndian, ReadBytesExt};

pub struct Request {
    pub message_size: i32,
    pub header: MessageHeader,
}

pub struct MessageHeader {
    pub request_api_key: i16,
    pub request_api_version: i16,
    pub correlation_id: i32,
}

impl Request {
    pub fn read<T: ReadBytesExt>(src: &mut T) -> Result<Request, Error> {
        let message_size = src.read_i32::<BigEndian>()?;
        let header = MessageHeader::read(src)?;
        Ok(Request { message_size, header })
    }
}

impl MessageHeader {
    pub fn read<T: ReadBytesExt>(src: &mut T) -> Result<MessageHeader, Error> {
        let request_api_key = src.read_i16::<BigEndian>()?;
        let request_api_version = src.read_i16::<BigEndian>()?;
        let correlation_id = src.read_i32::<BigEndian>()?;

        Ok(MessageHeader { 
            request_api_key,
            request_api_version,
            correlation_id
        })
    }
}