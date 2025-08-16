#![allow(unused_imports)]
use std::{io::Error, net::{TcpListener, TcpStream}};

use crate::response::Response;

mod response;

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
    let response = Response::new(7);
    response.write(&mut stream)
}