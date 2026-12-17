//! What the connection code needs from a transport (D-0049).

use jade_protocol::Frame;
use jade_protocol::FrameError;
use jade_protocol::read_frame;
use jade_protocol::write_frame;
use std::future::Future;
use std::io;
use tokio::io::AsyncRead;
use tokio::io::AsyncWrite;
use tokio::io::AsyncWriteExt;

/// The receiving half of a connection.
pub trait FrameReader: Send {
	/// Reads the next frame, or returns `None` when the peer closed the
	/// connection between two frames. The connection reads from one task and
	/// never cancels this call.
	fn read_frame(&mut self) -> impl Future<Output = Result<Option<Frame>, FrameError>> + Send;
}

impl<R> FrameReader for StreamReader<R>
where
	R: AsyncRead + Send + Unpin,
{
	async fn read_frame(&mut self) -> Result<Option<Frame>, FrameError> {
		return read_frame(&mut self.0).await;
	}
}

/// The sending half of a connection.
pub trait FrameWriter: Send {
	/// Sends a frame, and returns when the transport accepted it.
	fn write_frame(&mut self, frame: &Frame) -> impl Future<Output = Result<(), FrameError>> + Send;

	/// Closes the connection after the frames already written.
	fn close(&mut self) -> impl Future<Output = io::Result<()>> + Send;
}

impl<W> FrameWriter for StreamWriter<W>
where
	W: AsyncWrite + Send + Unpin,
{
	async fn write_frame(&mut self, frame: &Frame) -> Result<(), FrameError> {
		return write_frame(&mut self.0, frame).await;
	}

	async fn close(&mut self) -> io::Result<()> {
		return self.0.shutdown().await;
	}
}

/// A source of connections: a Unix socket today, a named pipe or a WebSocket
/// later.
pub trait Listener: Send {
	type Reader: FrameReader + 'static;
	type Writer: FrameWriter + 'static;

	/// Waits for the next client. Dropping the future loses no connection.
	fn accept(&mut self) -> impl Future<Output = io::Result<(Self::Reader, Self::Writer)>> + Send;
}

/// Reads frames from a byte stream, as the local socket and a named pipe
/// carry them.
#[derive(Debug)]
pub struct StreamReader<R>(pub R);

/// Writes frames to a byte stream.
#[derive(Debug)]
pub struct StreamWriter<W>(pub W);
