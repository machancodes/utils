mod common;

use addblocker::dns::header::{DnsHeader, HEADER_LENGTH};
use addblocker::dns::question::{DnsQuestion, QueryType};
use common::TestServer;

const EXAMPLE_COM_A_QUERY: [u8; 29] = [
    0x12, 0x34, 0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x07, b'e', b'x',
    b'a', b'm', b'p', b'l', b'e', 0x03, b'c', b'o', b'm', 0x00, 0x00, 0x01, 0x00, 0x01,
];

#[test]
fn responds_to_a_record_query_for_example_com() {
    let server = TestServer::start();

    let response = server
        .send(&EXAMPLE_COM_A_QUERY)
        .expect("server should respond to the query");

    let header = DnsHeader::parse(&response).expect("response header should parse");
    assert_eq!(header.id, 0x1234);
    assert!(header.is_response());
    assert_eq!(header.question_count, 1);

    let (question, _) =
        DnsQuestion::parse(&response, HEADER_LENGTH).expect("response question should parse");
    assert_eq!(question.name, "example.com");
    assert_eq!(question.query_type, QueryType::A);
}
