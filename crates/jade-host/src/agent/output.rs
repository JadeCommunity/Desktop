use tokio::io::AsyncBufReadExt;
use tokio::io::AsyncRead;
use tokio::io::BufReader;

/// A line that a program wrote, without its line feed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Line {
	/// The text of the line. Bytes that are not UTF-8 become U+FFFD.
	pub text: String,

	/// Whether the line was longer than the limit of the reader, so that
	/// [`text`](Self::text) holds only its beginning.
	pub truncated: bool,
}

/// Splits a stream into lines at line feeds, and nowhere else: a JSON string
/// can hold a carriage return, U+2028 or U+2029, and the line goes on.
pub(super) struct LineReader<R> {
	reader: BufReader<R>,
	limit: usize,
}

impl<R> LineReader<R>
where
	R: AsyncRead + Unpin,
{
	/// A reader that keeps at most `limit` bytes of each line.
	pub(super) fn new(stream: R, limit: usize) -> Self {
		return Self { reader: BufReader::new(stream), limit };
	}

	/// The next line, or nothing at the end of the stream. A last line
	/// without a line feed still counts, and a read error ends the stream.
	pub(super) async fn next_line(&mut self) -> Option<Line> {
		let mut bytes = Vec::new();
		let mut truncated = false;

		loop {
			let Ok(available) = self.reader.fill_buf().await else {
				return finish(&bytes, truncated);
			};

			if available.is_empty() {
				return finish(&bytes, truncated);
			}

			let (end, consumed) = available
				.iter()
				.position(|byte| return *byte == b'\n')
				.map_or((available.len(), available.len()), |index| return (index, index + 1));

			let room = self.limit.saturating_sub(bytes.len());
			let kept = end.min(room);

			truncated |= kept < end;
			bytes.extend_from_slice(&available[..kept]);

			let complete = consumed > end;
			self.reader.consume(consumed);

			if complete {
				return Some(line(&bytes, truncated));
			}
		}
	}
}

/// The last line of a stream that ended, when it has one.
fn finish(bytes: &[u8], truncated: bool) -> Option<Line> {
	if bytes.is_empty() && !truncated {
		return None;
	}

	return Some(line(bytes, truncated));
}

fn line(bytes: &[u8], truncated: bool) -> Line {
	return Line { text: String::from_utf8_lossy(bytes).into_owned(), truncated };
}
