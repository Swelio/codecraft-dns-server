pub mod message;

use std::io::Cursor;

use bytes::BytesMut;
use clap::Parser;
use deku::{DekuContainerRead, DekuContainerWrite, DekuReader, DekuUpdate, reader::Reader};
use tokio::net::UdpSocket;
use tracing::{debug, info};

use self::message::{DnsDomainFragment, DnsMessage, DnsName, OpCode, ResponseCode};

const MAX_SIZE: usize = 0x0200;

#[derive(Debug, clap::Parser)]
#[command(author)]
struct Args {
    #[arg(long)]
    resolver: String,
}

#[tokio::main]
async fn main() -> color_eyre::eyre::Result<()> {
    color_eyre::install()?;
    tracing_subscriber::fmt::init();

    let args = Args::parse();
    let udp_socket = UdpSocket::bind("127.0.0.1:2053").await?;
    let mut buf = BytesMut::with_capacity(MAX_SIZE);

    info!("Server ready");

    loop {
        buf.clear();

        let (size, source) = udp_socket.recv_buf_from(&mut buf).await?;
        debug!("Received {size} bytes from {source}");

        let (_, message) = DnsMessage::from_bytes((&buf, 0x00))?;
        let mut message = decompress(&buf, message)?;

        let futures = std::mem::take(&mut message.question)
            .into_iter()
            .map(|question| -> color_eyre::Result<_> {
                let fut = async {
                    let mut new_message = DnsMessage {
                        question: vec![question],
                        ..message.clone()
                    };
                    new_message.update()?;

                    debug!("Preparing message: {new_message:?}");
                    let mut buf = vec![0u8; MAX_SIZE];
                    message.to_slice(&mut buf)?;
                    udp_socket.send_to(&buf, &args.resolver).await?;

                    buf.clear();
                    buf.resize(MAX_SIZE, 0);
                    udp_socket.recv_buf_from(&mut buf).await?;

                    let (_, answer) = DnsMessage::from_bytes((&buf, 0x00))?;
                    let answer = decompress(&buf, answer)?;
                    debug!("got answer from resolver: {answer:?}");

                    Ok::<_, color_eyre::Report>(answer)
                };

                Ok(fut)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let answers = futures::future::join_all(futures)
            .await
            .into_iter()
            .collect::<Result<Vec<_>, _>>()?;
        let response_code = if message.op_code == OpCode::StandardQuery {
            ResponseCode::NoError
        } else {
            ResponseCode::NotImplemented
        };
        let mut final_answer = answers.into_iter().fold(message, |mut acc, answer| {
            acc.answer.extend(answer.answer);
            acc
        });
        final_answer.qr = true;
        final_answer.response_code = response_code;
        final_answer.update()?;
        buf.clear();
        buf.resize(MAX_SIZE, 0);
        let size = final_answer.to_slice(&mut buf[..MAX_SIZE])?;

        udp_socket.send_to(&buf[..size], source).await?;
        debug!("Sent response");
    }
}

fn decompress(raw_msg: &[u8], mut message: DnsMessage) -> color_eyre::Result<DnsMessage> {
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
                        let mut reader = Reader::new(Cursor::new(&raw_msg[dns_pointer.offset..]));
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
    message.update()?;
    Ok(message)
}
