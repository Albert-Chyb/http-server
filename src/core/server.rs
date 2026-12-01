use crate::core::connection::Connection;
use tokio::io;
use tokio::net::TcpListener;

pub struct Server {
    tcp_listener: TcpListener,
}

impl Server {
    pub fn new(tcp_listener: TcpListener) -> Self {
        Server { tcp_listener }
    }

    pub async fn run(&self) -> io::Result<()> {
        loop {
            let (socket, address) = match self.tcp_listener.accept().await {
                Ok(result) => result,
                Err(error) => {
                    println!("Could not accept a client connection: {}", error);
                    break Ok(());
                }
            };
            let mut connection = Connection::new(socket);

            tokio::spawn(async move {
                if let Err(error) = connection.run().await {
                    println!(
                        "Error occurred for connection at address {}: {}",
                        address, error
                    );
                }
            });
        }
    }
}
