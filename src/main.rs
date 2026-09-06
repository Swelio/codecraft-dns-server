pub mod message;

use bytes::BytesMut;
use tokio::net::UdpSocket;
use tracing::{debug, info};

const MAX_SIZE: usize = 512;

#[tokio::main]
async fn main() -> color_eyre::eyre::Result<()> {
    tracing_subscriber::fmt::init();
    color_eyre::install()?;

    let udp_socket = UdpSocket::bind("127.0.0.1:2053").await?;
    let mut req = BytesMut::with_capacity(MAX_SIZE);
    let mut res = BytesMut::with_capacity(MAX_SIZE);

    info!("Server ready");

    loop {
        req.clear();
        res.clear();

        let (size, source) = udp_socket.recv_buf_from(&mut req).await?;
        debug!("Received {size} bytes from {source}");

        let header = &req[..12];
        res.extend_from_slice(header);
        res[2] |= 1 << 7;

        udp_socket.send_to(&res, source).await?;
        debug!("Sent response");
    }
}
