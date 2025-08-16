use std::io::Error;

use byteorder::{BigEndian, ReadBytesExt};

#[derive(Debug)]
pub struct Request {
    pub message_size: i32,
    pub header: MessageHeader,
}

#[derive(Debug)]
pub struct MessageHeader {
    pub request_api_key: i16,
    pub request_api_version: i16,
    pub correlation_id: i32,
    pub client_id: Option<String>,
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
        let client_id = src.read_i16::<BigEndian>().ok().and_then(|len| {
            if len == -1 {
                return None;
            }
            let mut buf = vec![0u8; len as usize];
            src.read_exact(&mut buf).ok()?;
            String::from_utf8(buf).ok()
        });
        // unused buffer to read out all remaining data in recv buffer to avoid connection resets
        let mut unused = vec![0; 8192];
        let _= src.read(&mut unused);
        // unused read ends here
        Ok(MessageHeader { 
            request_api_key,
            request_api_version,
            correlation_id,
            client_id,
        })
    }
}