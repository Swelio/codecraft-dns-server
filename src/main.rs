pub mod message;

use bytes::BytesMut;
use deku::{DekuContainerRead, DekuContainerWrite, DekuUpdate};
use tokio::net::UdpSocket;
use tracing::{debug, info};

use self::message::{DnsMessage, OpCode, ResourceRecord, ResponseCode};

const MAX_SIZE: usize = 0x0200;

#[tokio::main]
async fn main() -> color_eyre::eyre::Result<()> {
    color_eyre::install()?;
    tracing_subscriber::fmt::init();

    let udp_socket = UdpSocket::bind("127.0.0.1:2053").await?;
    let mut buf = BytesMut::with_capacity(MAX_SIZE);

    info!("Server ready");

    loop {
        buf.clear();

        let (size, source) = udp_socket.recv_buf_from(&mut buf).await?;
        debug!("Received {size} bytes from {source}");

        let (_, mut message) = DnsMessage::from_bytes((&buf, 0x00))?;

        message.qr = true;
        message.answer.extend(
            message
                .question
                .iter()
                .map(|question| ResourceRecord::new_answer(question.domain_name.to_owned())),
        );

        if let OpCode::StandardQuery = message.op_code {
            message.response_code = ResponseCode::NoError;
        } else {
            message.response_code = ResponseCode::NotImplemented;
        }

        message.update()?;

        udp_socket
            .send_to(message.to_bytes()?.as_ref(), source)
            .await?;
        debug!("Sent response");
    }
}
