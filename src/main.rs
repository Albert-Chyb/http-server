mod core;

use core::server::Server;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").await.unwrap();
    let server = Server::new(listener);

    if let Err(error) = server.run().await {
        println!("Server encountered an error {}: ", error);
    }

    println!("Server stopped !");
}
