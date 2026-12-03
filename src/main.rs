#![allow(unused_imports)]
use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::{TcpListener, TcpStream}};



#[tokio::main]
async fn main() -> std::io::Result<()> {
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

        let buf_slice = &buf[..n];
        println!("TESTING {:?}", buf_slice);

        socket.write_all(b"+PONG\r\n").await.unwrap();
    }
    
}
}