use self::header::Header;

pub mod header;

pub struct MessageBuilder {
    headers: Header,
}
