use std::io::Error;

use byteorder::{BigEndian, WriteBytesExt};

#[derive(Debug)]
pub struct Response {
    message_size: i32,
    correlation_id: i32,
    body: Option<ResponseBody>,
}

#[derive(Debug)]
pub struct ResponseBody {
    pub error_code: i16,
}

impl Response {
    pub fn new(correlation_id: i32) -> Self {
        Self {
            message_size: 0,
            correlation_id,
            body: None,
        }
    }

    pub fn with_error_code(mut self, code: i16) -> Response {
        self.body = Some(ResponseBody { error_code: code });
        self
    }

    pub fn write<T: WriteBytesExt>(&self, dst: &mut T) -> Result<(), Error> {
        dst.write_i32::<BigEndian>(self.message_size)?;
        dst.write_i32::<BigEndian>(self.correlation_id)?;
        self.body.iter().for_each(|rb| {
            let _ = dst.write_i16::<BigEndian>(rb.error_code);
        });
        Ok(())
    }
}