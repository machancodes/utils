use addblocker::dns::query::DnsQuery;
use addblocker::dns::question::QueryType;

const EXAMPLE_COM_A_QUERY: [u8; 29] = [
    0x12, 0x34, 0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x07, b'e', b'x',
    b'a', b'm', b'p', b'l', b'e', 0x03, b'c', b'o', b'm', 0x00, 0x00, 0x01, 0x00, 0x01,
];

#[test]
fn parses_a_record_query_for_example_com() {
    let query = DnsQuery::parse(&EXAMPLE_COM_A_QUERY).expect("query should parse");

    assert_eq!(query.header.id, 0x1234);
    assert_eq!(query.question.name, "example.com");
    assert_eq!(query.question.query_type, QueryType::A);
    assert_eq!(query.question_end, EXAMPLE_COM_A_QUERY.len());
}
