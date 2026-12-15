use std::io;

use tokio::{
    io::copy_bidirectional,
    net::{TcpListener, TcpStream},
};

pub struct Client<'a> {
    pub url: &'a str,
    pub port: u16,
}

impl Client<'_> {
    pub fn get_url(&self) -> String {
        return format!("{}:{}", self.url, self.port);
    }

    pub async fn get_stream(&self) -> TcpStream {
        return TcpStream::connect(self.get_url())
            .await
            .expect(format!("Failed to connect to {}", self.get_url()).as_str());
    }

    pub async fn get_listener(&self) -> TcpListener {
        return TcpListener::bind(self.get_url())
            .await
            .expect(format!("Failed to bind to {}", self.get_url()).as_str());
    }
}

#[tokio::main]
async fn main() -> io::Result<()> {
    let server = Client {
        url: "127.0.0.1",
        port: 8080,
    };

    let listener = server.get_listener().await;

    loop {
        let (mut server_socket, addr) = listener.accept().await?;

        println!("Connected to {}", addr);

        tokio::spawn(async move {
            loop {
                let client = Client {
                    url: "127.0.0.1",
                    port: 9000,
                };
                let mut client_stream = client.get_stream().await;

                let (sent, recv) = copy_bidirectional(&mut server_socket, &mut client_stream)
                    .await
                    .unwrap();

                println!("sent {sent} got {recv}");

                return;
            }
        });
    }
}
