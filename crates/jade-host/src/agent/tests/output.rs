use crate::agent::output::Line;
use crate::agent::output::LineReader;

async fn lines(input: &[u8], limit: usize) -> Vec<Line> {
	let mut reader = LineReader::new(input, limit);
	let mut lines = Vec::new();

	while let Some(line) = reader.next_line().await {
		lines.push(line);
	}

	return lines;
}

fn whole(text: &str) -> Line {
	return Line { text: text.to_owned(), truncated: false };
}

#[tokio::test]
async fn agent_output_splits_only_at_line_feeds() {
	let input = "one\u{2028}two\rthree\u{2029}\nfour\n".as_bytes();

	assert_eq!(lines(input, 1024).await, [whole("one\u{2028}two\rthree\u{2029}"), whole("four")]);
}

#[tokio::test]
async fn agent_output_keeps_a_last_line_without_a_line_feed() {
	assert_eq!(lines(b"one\ntwo", 1024).await, [whole("one"), whole("two")]);
}

#[tokio::test]
async fn agent_output_keeps_empty_lines() {
	assert_eq!(lines(b"\n\none\n", 1024).await, [whole(""), whole(""), whole("one")]);
}

#[tokio::test]
async fn agent_output_longer_than_the_limit_is_truncated() {
	let lines = lines(b"abcdefgh\nij\n", 4).await;

	assert_eq!(lines, [Line { text: "abcd".to_owned(), truncated: true }, whole("ij")]);
}
