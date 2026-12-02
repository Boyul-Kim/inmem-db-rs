#![allow(unused_imports)]
use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::{TcpListener, TcpStream}};



#[tokio::main]
async fn main() -> std::io::Result<()> {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    println!("Logs from your program will appear here!");

    // Uncomment the code below to pass the first stage
    
    let listener = TcpListener::bind("127.0.0.1:6379").await?;

    loop {
        let (socket, _addr) = listener.accept().await?;
        
        tokio::spawn(async move {
            process(socket).await;
        });
    }

async fn process(mut socket: TcpStream) {
    let mut buf = [0; 512];

    loop {
        let n = socket.read(&mut buf).await.unwrap();

        if n == 0 {
            break
        }

        socket.write_all(b"+PONG\r\n").await.unwrap();
    }
    
}

    //let listener = TcpListener::bind("127.0.0.1:6379").unwrap();

    // for stream in listener.incoming() {
    //     match stream {
    //         Ok(mut stream) => {
    //             let mut buf = [0; 512];
    //             loop {
    //                 let bytes_read = stream.read(&mut buf).unwrap();
    //                 if bytes_read == 0 {
    //                     break
    //                 }
    //                 stream.write_all(b"+PONG\r\n").unwrap();
    //             }

                
    //         }
    //         Err(e) => {
    //             println!("error: {}", e);
    //         }
    //     }
    // }
}