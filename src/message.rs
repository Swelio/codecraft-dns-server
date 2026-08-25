use self::header::Header;

pub mod header;

pub struct Message {
    header: Header,
    question: Question,
    answer: Answer,
    authority: Authority,
}
