pub mod message;

use bytes::BytesMut;
use tokio::net::UdpSocket;
use tracing::{debug, info};

use self::message::Message;

const MAX_SIZE: usize = 0x0200;
const RECORDS: &[&str] = &["codecrafters.io"];

#[tokio::main]
async fn main() -> color_eyre::eyre::Result<()> {
    tracing_subscriber::fmt::init();
    color_eyre::install()?;

    let udp_socket = UdpSocket::bind("127.0.0.1:2053").await?;
    let mut buf = BytesMut::with_capacity(MAX_SIZE);

    info!("Server ready");

    loop {
        buf.clear();

        let (size, source) = udp_socket.recv_buf_from(&mut buf).await?;
        debug!("Received {size} bytes from {source}");

        let mut message = Message::try_from(BytesMut::from(&buf[..size]))?;
        message.toggle_qr();

        udp_socket.send_to(message.as_ref(), source).await?;
        debug!("Sent response");
    }
}
