use std::{
    fs::read_to_string, 
    io::{
        BufReader, 
        prelude::*
    }, 
    net::{
        TcpListener, 
        TcpStream
    },
};

use web_server_rust::ThreadPool;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:8080").unwrap();
    let pool = ThreadPool::new(10);

    for stream in listener.incoming() {
        let stream = stream.unwrap();
        
        pool.execute(|| {
            handle_connection(stream);
        });
    }

    println!("Shutting down.");
}

fn handle_connection(stream: TcpStream) {
    let buf_reader = BufReader::new(&stream);
    let request_line = buf_reader.lines().next().unwrap().unwrap();

    let (status_code, content) = if request_line == "GET / HTTP/1.1" {
        ("200 OK", read_to_string("static/index.html").unwrap())
    } else {
        ("404 NOT FOUND", read_to_string("static/404.html").unwrap())
    };

    render_content(stream, content, status_code);
}

fn render_content(mut stream: TcpStream, content: String, status_code: &str) {
    let length = content.len();
    let response = format!("HTTP/1.1 {}\r\nContent-Length: {}\r\n\r\n{}", status_code, length, content);
    stream.write_all(response.as_bytes()).unwrap();
}
