pub mod message;

use std::{io::Cursor, net::IpAddr, str::FromStr};

use bytes::BytesMut;
use deku::{DekuContainerRead, DekuContainerWrite, DekuReader, DekuUpdate, reader::Reader};
use tokio::net::UdpSocket;
use tracing::{debug, info};

use self::message::{DnsDomainFragment, DnsMessage, DnsName, OpCode, ResourceRecord, ResponseCode};

const MAX_SIZE: usize = 0x0200;

#[derive(Debug, clap::Parser)]
#[command(author)]
struct Args {
    #[arg(long)]
    remote: Remote,
}

#[derive(Debug, Clone, Copy)]
struct Remote {
    host: IpAddr,
    port: u16,
}

impl TryFrom<&str> for Remote {
    type Error = color_eyre::eyre::Report;

    fn try_from(input: &str) -> Result<Self, Self::Error> {
        let (raw_addr, raw_port) = input
            .split_once(':')
            .ok_or_else(|| color_eyre::eyre::eyre!("invalid format: missing ':' separator"))?;
        let host = raw_addr.parse()?;
        let port = raw_port.parse()?;

        Ok(Self { host, port })
    }
}

impl FromStr for Remote {
    type Err = color_eyre::eyre::Report;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        <Self as TryFrom<&str>>::try_from(input)
    }
}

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

        for question in &mut message.question {
            let fragments = std::mem::take(&mut question.domain_name.0);
            let decompressed = fragments.into_iter().try_fold(
                Vec::new(),
                |mut acc, fragment| -> color_eyre::Result<_> {
                    match fragment {
                        DnsDomainFragment::Label(dns_label) => {
                            acc.push(DnsDomainFragment::Label(dns_label))
                        }
                        DnsDomainFragment::Pointer(dns_pointer) => {
                            let mut reader = Reader::new(Cursor::new(&buf[dns_pointer.offset..]));
                            let name =
                                DnsName::from_reader_with_ctx(&mut reader, deku::ctx::Endian::Big)?;
                            acc.extend(name.0);
                        }
                    };
                    Ok(acc)
                },
            )?;

            question.domain_name.0 = decompressed;
        }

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
