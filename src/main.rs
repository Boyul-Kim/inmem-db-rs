#![allow(unused_imports)]
use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::{TcpListener, TcpStream}};

#[derive(Debug, PartialEq, Clone)]
pub enum RespValue {
    SimpleString(String),
    Error(String),
    Integer(i64),
    BulkString(Option<Vec<u8>>),
    Array(Option<Vec<RespValue>>),
}

#[derive(Debug, PartialEq)]
pub enum ParseError {
    Incomplete,
    InvalidFormat(String)
}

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

        let (val, len) = parse_resp(&buf).unwrap();
        println!("{:?} {:?}", val, len);

        socket.write_all(b"+PONG\r\n").await.unwrap();
    }
    
}
}

pub fn parse_resp(buf: &[u8]) -> Result<(RespValue, usize), ParseError> {
    if buf.is_empty() {
        return Err(ParseError::Incomplete);
    }

    match buf[0] {
        b'+' => {
            let (line, len) = read_line(&buf[1..])?;
            let s = String::from_utf8(line.to_vec())
                .map_err(|e| ParseError::InvalidFormat(e.to_string()))?;
            Ok((RespValue::SimpleString(s), len + 1))
        }
        b'-' => {
            let (line, len) = read_line(&buf[1..])?;
            let s = String::from_utf8(line.to_vec())
                .map_err(|e| ParseError::InvalidFormat(e.to_string()))?;
            Ok((RespValue::Error(s), len + 1))
        }
        b':' => {
            let (num, len) = parse_int(&buf[1..])?;
            Ok((RespValue::Integer(num), len + 1))
        }
        b'$' => {
            let (str_len, header_len) = parse_int(&buf[1..])?;
            let mut pos = 1 + header_len;

            if str_len == -1 {
                return Ok((RespValue::BulkString(None), pos));
            }
            if str_len < 0 {
                return Err(ParseError::InvalidFormat("Negative bulk string length".into()));
            }

            let str_len = str_len as usize;
            // + 2 for trailing \r\n
            if buf.len() < pos + str_len + 2 {
                return Err(ParseError::Incomplete);
            }

            if &buf[pos + str_len..pos + str_len + 2] != b"\r\n" {
                return Err(ParseError::InvalidFormat("Missing CRLF after bulk string".into()));
            }

            let data = buf[pos..pos + str_len].to_vec();
            pos += str_len + 2;
            Ok((RespValue::BulkString(Some(data)), pos))
        }
        b'*' => {
            let (arr_len, header_len) = parse_int(&buf[1..])?;
            let mut pos = 1 + header_len;

            if arr_len == -1 {
                return Ok((RespValue::Array(None), pos));
            }
            if arr_len < 0 {
                return Err(ParseError::InvalidFormat("Negative array length".into()));
            }

            let mut items = Vec::with_capacity(arr_len as usize);
            for _ in 0..arr_len {
                 let (val, consumed) = parse_resp(&buf[pos..])?;
                items.push(val);
                pos += consumed;
            }

            Ok((RespValue::Array(Some(items)), pos))
        }
        byte => Err(ParseError::InvalidFormat(format!("Unknown prefix byte: {}", byte as char))),
    }
}

fn read_line(buf: &[u8]) -> Result<(&[u8], usize), ParseError> {
    for i in 0..buf.len().saturating_sub(1) {
        if buf[i] == b'\r' && buf[i + 2] == b'\n' {
            return Ok((&buf[..i], i+2))
        }
    }
    Err(ParseError::Incomplete)
}

fn parse_int(buf: &[u8]) -> Result<(i64, usize), ParseError> {
    let (line, len) = read_line(buf)?;
    let s = std::str::from_utf8(line).map_err(|e| ParseError::InvalidFormat((e.to_string())))?;
    let num = s.parse::<i64>().map_err(|e| ParseError::InvalidFormat(e.to_string()))?;
    Ok((num, len))
}