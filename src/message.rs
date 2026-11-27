pub mod builder;

use bytes::{BufMut, BytesMut};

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

    pub fn insert_record(&mut self, record: &str) -> &mut Self {
        let mut answers_count = u16::from_be_bytes(self.0[6..8].as_array::<2>().copied().unwrap());
        answers_count += 1;

        let mut answer_buf = BytesMut::new();

        for label in record.split('.') {
            let len = label.len() as u8;
            answer_buf.put_u8(len);
            answer_buf.put_slice(label.as_bytes());
        }

        answer_buf.put_u8(0x00);
        self.0.put_slice(&answer_buf);
        self.0[6..8].copy_from_slice(&answers_count.to_be_bytes());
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
