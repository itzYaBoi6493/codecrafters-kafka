use std::io::Error;

use byteorder::{BigEndian, WriteBytesExt};

#[derive(Debug)]
pub struct Response {
    message_size: i32,
    correlation_id: i32,
}

impl Response {
    pub fn new(correlation_id: i32) -> Self {
        Self {
            message_size: 0,
            correlation_id,
        }
    }

    pub fn write<T: WriteBytesExt>(&self, dst: &mut T) -> Result<(), Error> {
        dst.write_i32::<BigEndian>(self.message_size)?;
        dst.write_i32::<BigEndian>(self.correlation_id)?;
        Ok(())
    }
}