use deku::{DekuRead, DekuWrite};

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(endian = "big")]
pub struct DnsMessage {
    pub id: u16,
    #[deku(bits = 1)]
    pub qr: bool,
    pub op_code: OpCode,
    #[deku(bits = 1)]
    pub authoritative_answer: bool,
    #[deku(bits = 1)]
    pub truncation: bool,
    #[deku(bits = 1)]
    pub recursion_desired: bool,
    #[deku(bits = 1)]
    pub recursion_available: bool,
    #[deku(bits = 3)]
    pub zero: u8,
    pub response_code: ResponseCode,
    #[deku(update = "self.question.len()")]
    pub question_count: u16,
    #[deku(update = "self.answer.len()")]
    pub answer_count: u16,
    #[deku(update = "self.authority.len()")]
    pub name_server_count: u16,
    #[deku(update = "self.additional.len()")]
    pub additional_records_count: u16,
    #[deku(count = "question_count")]
    pub question: Vec<DnsQuestion>,
    #[deku(count = "answer_count")]
    pub answer: Vec<ResourceRecord>,
    #[deku(count = "name_server_count")]
    pub authority: Vec<ResourceRecord>,
    #[deku(count = "additional_records_count")]
    pub additional: Vec<ResourceRecord>,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(
    id_type = "u8",
    bits = 4,
    endian = "endian",
    ctx = "endian: deku::ctx::Endian"
)]
#[repr(u8)]
pub enum OpCode {
    StandardQuery = 0x0,
    InverseQuery = 0x1,
    ServerStatusRequest = 0x2,
    #[deku(id_pat = "0x3..=0xF")]
    Future,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(
    id_type = "u8",
    bits = 4,
    endian = "endian",
    ctx = "endian: deku::ctx::Endian"
)]
#[repr(u8)]
pub enum ResponseCode {
    NoError = 0x0,
    FormatError,
    ServerFailure,
    NameError,
    NotImplemented,
    Refused,
    #[deku(id_pat = "0x6..=0xF")]
    Future,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(endian = "endian", ctx = "endian: deku::ctx::Endian")]
pub struct DnsQuestion {
    pub domain_name: DnsName,
    pub kind: RecordKind,
    pub class: u16,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(endian = "endian", ctx = "endian: deku::ctx::Endian")]
pub struct ResourceRecord {
    name: DnsName,
    kind: RecordKind,
    class: RecordClass,
    time_to_live: u32,
    #[deku(update = "self.data.len()")]
    data_length: u16,
    #[deku(count = "data_length")]
    data: Vec<u8>,
}

impl ResourceRecord {
    pub fn new_answer(name: DnsName) -> Self {
        Self {
            name,
            kind: RecordKind::Address,
            class: RecordClass::Internet,
            time_to_live: 60,
            data_length: 4,
            data: vec![8, 8, 8, 8],
        }
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(endian = "endian", ctx = "endian: deku::ctx::Endian")]
pub struct DnsName(
    #[deku(
        until = "|v: &DnsDomainFragment| v.length() == 0 || matches!(v, DnsDomainFragment::Pointer(_))"
    )]
    pub Vec<DnsDomainFragment>,
);

impl DnsName {
    pub fn new(value: &str) -> Self {
        let labels = value
            .split('.')
            .map(DnsLabel::new)
            .chain([DnsLabel::new("")])
            .map(DnsDomainFragment::Label)
            .collect();

        Self(labels)
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(
    id_type = "u8",
    bits = 2,
    endian = "endian",
    ctx = "endian: deku::ctx::Endian"
)]
pub enum DnsDomainFragment {
    #[deku(id = "0b00")]
    Label(DnsLabel),
    #[deku(id = "0b11")]
    Pointer(DnsPointer),
}

impl DnsDomainFragment {
    pub fn length(&self) -> u8 {
        match self {
            DnsDomainFragment::Label(dns_label) => dns_label.length,
            DnsDomainFragment::Pointer(_) => 14_u8,
        }
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(endian = "endian", ctx = "endian: deku::ctx::Endian")]
pub struct DnsLabel {
    #[deku(bits = 6, update = "self.data.len()")]
    length: u8,
    #[deku(count = "length")]
    data: Vec<u8>,
}

impl DnsLabel {
    pub fn new(value: &str) -> Self {
        let data = value.as_bytes().to_vec();
        let length = data.len() as u8;

        Self { length, data }
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(endian = "endian", ctx = "endian: deku::ctx::Endian")]
pub struct DnsPointer {
    #[deku(bits = 14)]
    pub offset: usize,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(id_type = "u16", endian = "endian", ctx = "endian: deku::ctx::Endian")]
#[repr(u16)]
pub enum RecordKind {
    Address = 0x01,
    NameServer,
    MailDestination,
    MailFowarder,
    CanonicalName,
    StartOfAuthorityZone,
    MailboxDomainName,
    MailGroupMember,
    MailRenameDomainName,
    Null,
    WellKnownServiceDescription,
    DomainNamePointer,
    HostInformation,
    MailboxInformation,
    MailExchange,
    Text,
    ZoneTransferRequest = 0xFC,
    MailboxRelated,
    MailAgent,
    AllRecords,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(id_type = "u16", endian = "endian", ctx = "endian: deku::ctx::Endian")]
#[repr(u16)]
pub enum RecordClass {
    Internet = 0x01,
    CSNet,
    Chaos,
    Hesiod,
    Any = 0xFF,
}
