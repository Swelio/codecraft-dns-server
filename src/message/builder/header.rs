pub struct Header([u8; 0x200]);

impl Default for Header {
    fn default() -> Self {
        Self([0u8; 0x200])
    }
}

impl Header {
    pub fn set_id(&mut self, id: u16) -> &mut Self {
        let bytes = id.to_be_bytes();
        self.0[..2].copy_from_slice(&bytes);
        self
    }

    pub fn id(&self) -> Id {
        Id(u16::from_be_bytes(
            self.0[..2].as_array::<2>().copied().unwrap(),
        ))
    }

    pub fn set_kind(&mut self, kind: Kind) -> &mut Self {
        let bit: u8 = match kind {
            Kind::Query => 0b00,
            Kind::Response => 0b01,
        };

        self.0[2] = set_bits(self.0[2], bit, 7);
        self
    }

    pub fn toggle_kind(&mut self) -> &mut Self {
        self.0[2] ^= 0b01 << 7;
        self
    }

    pub fn kind(&self) -> Kind {
        if (self.0[2] & (0b01 << 7)) == 0b00 {
            Kind::Query
        } else {
            Kind::Response
        }
    }

    pub fn set_opcode(&mut self, code: OpCode) -> &mut Self {
        let OpCode(code) = code;
        self.0[2] = set_bits(self.0[2], code, 3);
        self
    }

    pub fn opcode(&self) -> OpCode {
        OpCode::new(self.0[2] >> 3)
    }

    pub fn set_authoritative(&mut self, value: AuthoritativeAnswer) -> &mut Self {
        let bit = match value {
            AuthoritativeAnswer::IsAuthoritative => 0b01,
            AuthoritativeAnswer::NotAuthoritative => 0b00,
        };

        self.0[2] = set_bits(self.0[2], bit, 2);
        self
    }

    pub fn authoritative(&self) -> AuthoritativeAnswer {
        if (self.0[2] & (0b01 << 2)) == 0b00 {
            AuthoritativeAnswer::IsAuthoritative
        } else {
            AuthoritativeAnswer::NotAuthoritative
        }
    }

    pub fn set_truncation(&mut self, truncation: Truncation) -> &mut Self {
        let bit = match truncation {
            Truncation::IsTruncated => 0b01,
            Truncation::NotTruncated => 0b00,
        };

        self.0[2] = set_bits(self.0[2], bit, 1);
        self
    }
}

fn mut_flag<F>(dest: &mut [u8], index: usize, flag: F, offset: u8) -> &mut [u8]
where
    F: Into<u8>,
{
    dest[index] = set_bits(dest[index], flag.into(), offset);
    dest
}

fn set_bits(dest: u8, bits: u8, offset: u8) -> u8 {
    let bits = bits << offset;
    bits & (dest ^ bits)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Id(u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Query,
    Response,
}

impl From<Kind> for u8 {
    fn from(kind: Kind) -> Self {
        match kind {
            Kind::Query => 0b00,
            Kind::Response => 0b01,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OpCode(u8);

impl From<OpCode> for u8 {
    fn from(value: OpCode) -> Self {
        value.0
    }
}

impl OpCode {
    pub fn new(value: u8) -> Self {
        Self(value & 0x0F)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AuthoritativeAnswer {
    IsAuthoritative,
    NotAuthoritative,
}

impl From<AuthoritativeAnswer> for u8 {
    fn from(authoritative_answer: AuthoritativeAnswer) -> Self {
        match authoritative_answer {
            AuthoritativeAnswer::IsAuthoritative => 0b01,
            AuthoritativeAnswer::NotAuthoritative => 0b00,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Truncation {
    IsTruncated,
    NotTruncated,
}

impl From<Truncation> for u8 {
    fn from(truncation: Truncation) -> Self {
        match truncation {
            Truncation::IsTruncated => 0b01,
            Truncation::NotTruncated => 0b00,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reset_kind() {
        let mut header = Header::default();

        header.set_kind(Kind::Response);
        assert_eq!(header.kind(), Kind::Response);

        header.set_kind(Kind::Query);
        assert_eq!(header.kind(), Kind::Query);
    }

    #[test]
    fn set_opcode() {
        let mut header = Header::default();
        let code = OpCode::new(0xA);

        header.set_opcode(code);
        assert_eq!(header.opcode(), code);

        header.set_opcode(OpCode::new(0x0));
        assert_eq!(header.opcode(), OpCode::new(0x0));
    }
}
