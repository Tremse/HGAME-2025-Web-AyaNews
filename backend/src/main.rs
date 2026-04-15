mod http_parser;
mod handlers;
use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use bytes::{BytesMut, Buf};
use http_parser::ParseResult;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>>{
    let listener = TcpListener::bind("0.0.0.0:3000").await?;
    println!("server running on 127.0.0.1:3000");

    loop {
        let (socket, _) = listener.accept().await?;

        tokio::spawn(async move {
            if let Err(e) = process_connection(socket).await {
                eprintln!("Connection error: {}", e);
            }
        });
    }
}

async fn process_connection(mut socket: TcpStream) -> Result<(), Box<dyn std::error::Error>> {
    let mut buffer = BytesMut::with_capacity(4096);

    loop {
        let n = socket.read_buf(&mut buffer).await?;

        if n == 0 {
            if buffer.is_empty() {
                return Ok(());
            } else {
                eprintln!("Connection closed with {} bytes remaining (garbage)", buffer.len());
                return Ok(());
            }
        }

        loop {
            match http_parser::parse_packet(&mut buffer) {
                ParseResult::Complete(req, consumed_len) => {
                    println!("Parsed request: {} {}", req.method, req.route);
                    let response = router(&req);
                    socket.write_all(response.as_bytes()).await?;
                    buffer.advance(consumed_len);
                }
                
                ParseResult::Partial => {
                    break;
                }
                
                ParseResult::Invalid(skip_len) => {
                    println!("Warning: Skipping {} bytes of garbage data...", skip_len);
                    // }
                    buffer.advance(skip_len);
                    
                    if buffer.is_empty() {
                        break;
                    }
                }
            }
        }
    }
}

fn router(req: &http_parser::Request) -> String {
    if req.version != "HTTP/1.1" {
        return handlers::resp_err("400 Bad Request", "Wrong HTTP Version. Only HTTP/1.1 is supported.");
    }

    if !req.queries.is_empty() {
        println!("  -> Query params: {:?}", req.queries);
    }

    match req.route.as_str() {
        "/api/register" => handlers::handle_register(req),
        "/api/login" => handlers::handle_login(req),
        "/api/comment" => handlers::handle_comment(req),
        _ => handlers::resp_not_found(),
    }
}