use bytes::BytesMut;

#[derive(Debug)]
pub struct Message(BytesMut);

impl Message {
    pub fn is_question(&self) -> bool {
        (self.0[2] & (0x01 << 7)) == 0x00
    }

    pub fn is_response(&self) -> bool {
        !self.is_question()
    }

    pub fn toggle_qr(&mut self) -> &Self {
        self.0[2] ^= 0x01 << 7;
        self
    }
}

impl TryFrom<BytesMut> for Message {
    type Error = color_eyre::eyre::Error;

    fn try_from(bytes: BytesMut) -> Result<Self, Self::Error> {
        Ok(Self(bytes))
    }
}

impl AsRef<[u8]> for Message {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}
