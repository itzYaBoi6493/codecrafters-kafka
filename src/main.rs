#![allow(unused_imports)]
#![allow(dead_code)]
use std::{io::Error, net::{TcpListener, TcpStream}};

use crate::{request::Request, response::Response};

mod response;
mod request;

fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    let listener = TcpListener::bind("127.0.0.1:9092").unwrap();
    
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                println!("accepted new connection");
                if let Err(e) = process_stream(stream) {
                    eprintln!("error in processing tcp stream: {:?}", e);
                }
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}

fn process_stream(mut stream: TcpStream) -> Result<(), Error> {
    let request = Request::read(&mut stream)?;
    let response = Response::new(request.header.correlation_id).with_error_code(35);
    println!("{:?}", response);
    response.write(&mut stream)
}