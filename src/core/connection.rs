use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;

pub struct Connection {
    tcp_stream: TcpStream,
}

#[derive(thiserror::Error, Debug)]
pub enum ConnectionError {
    #[error("I/O error: , {0}")]
    IO(#[from] std::io::Error),
}

impl Connection {
    pub fn new(tcp_stream: TcpStream) -> Self {
        Connection { tcp_stream }
    }

    pub async fn run(&mut self) -> Result<(), ConnectionError> {
        let mut buffer = BufReader::with_capacity(1024 * 8, &mut self.tcp_stream);
        let mut line_buffer = String::with_capacity(1024);

        loop {
            let bytes_read = buffer.read_line(&mut line_buffer).await?;
            if bytes_read == 0 {
                break;
            }

            let bytes_written = buffer.write(line_buffer.as_bytes()).await?;
            if bytes_written == 0 {
                break;
            }

            line_buffer.clear();
        }

        Ok(())
    }
}
