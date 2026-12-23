//! A hub reader on the ingest plugin's relay: `GMXHUB <app>/<stream> tracks=all` on
//! its loopback port, and FLV tags back.
//!
//! The relay writes the FLV header, then the stream's headers, then tags
//! from the next keyframe on (`plugins/ingest/src/relay.rs`). Tags are read
//! whole off a buffered socket on the packager's own thread; nothing else
//! waits on it.

use bytes::Bytes;
use std::io::{BufRead, BufReader, Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

/// The largest tag taken, so a stray stream cannot make this allocate
/// without end. A keyframe of 4K HEVC is well under it.
const MAX_TAG: usize = 16 * 1024 * 1024;
/// How long the relay has to answer a reader with the FLV header.
const HELLO_WAIT: Duration = Duration::from_secs(8);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Audio,
    Video,
    Script,
}

/// One tag: what it is, which track, its time in milliseconds and its body.
///
/// The relay's times are 32 bits and wrap after 49.7 days; a [`Reader`] carries `ms` on past it.
#[derive(Debug, Clone)]
pub struct Tag {
    pub kind: Kind,
    /// 0 for the picture and the first sound, 1, 2, 3 for further sounds.
    pub track: u8,
    pub ms: i64,
    pub body: Bytes,
}

pub struct Reader {
    io: BufReader<TcpStream>,
    /// The last tag's time.
    last: Option<i64>,
}

impl Reader {
    /// Ask the relay at `relay` for `app/stream`, every track of it. `wait` bounds the connect
    /// and every read after it, so a quiet stream wakes the caller to look
    /// at its stop flag.
    pub fn open(relay: SocketAddr, path: &str, wait: Duration) -> std::io::Result<Reader> {
        let mut sock = TcpStream::connect_timeout(&relay, wait)?;
        // The relay's first answer can take a couple of seconds on a busy
        // machine (seen at 2.3 s with several mixers running), so the header
        // gets longer than a read between tags does.
        sock.set_read_timeout(Some(wait.max(HELLO_WAIT)))?;
        sock.set_nodelay(true)?;
        sock.write_all(super::tracks::request_line(path).as_bytes())?;
        let mut io = BufReader::with_capacity(256 * 1024, sock);
        let mut header = [0u8; 13];
        io.read_exact(&mut header)?;
        if &header[..3] != b"FLV" {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "the relay did not answer with FLV"));
        }
        io.get_ref().set_read_timeout(Some(wait))?;
        Ok(Reader { io, last: None })
    }

    /// Wait up to `patience` for the next tag to begin, without taking a
    /// byte of it, looking at `stop` after every quiet read. False when
    /// stopped; a timeout is `TimedOut` and the stream ending
    /// `UnexpectedEof`. Waiting here rather than in `next` means a quiet
    /// spell never cuts a tag in half.
    pub fn ready(&mut self, patience: Duration, stop: &AtomicBool) -> std::io::Result<bool> {
        let since = Instant::now();
        loop {
            match self.io.fill_buf() {
                Ok([]) => return Err(std::io::ErrorKind::UnexpectedEof.into()),
                Ok(_) => return Ok(true),
                Err(e) if !matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => return Err(e),
                Err(_) if stop.load(Ordering::Relaxed) => return Ok(false),
                Err(e) if since.elapsed() >= patience => return Err(std::io::Error::new(std::io::ErrorKind::TimedOut, e)),
                Err(_) => {}
            }
        }
    }

    /// The next tag. A timeout is `WouldBlock` or `TimedOut`, and the
    /// stream ending is `UnexpectedEof`.
    pub fn next(&mut self) -> std::io::Result<Tag> {
        let mut tag = read_tag(&mut self.io)?;
        if let Some(last) = self.last {
            tag.ms = nearest(tag.ms, last);
        }
        self.last = Some(tag.ms);
        Ok(tag)
    }

    /// Put `tag`, the last one read, and every tag after it on the turn of the 32 bit clock
    /// that has it nearest `near`: the time a longer lived connection has reached.
    pub fn align(&mut self, tag: &mut Tag, near: i64) {
        tag.ms = nearest(tag.ms, near);
        self.last = Some(tag.ms);
    }
}

/// `ms`, whose low 32 bits are all that is known of it, as the time nearest `near`.
fn nearest(ms: i64, near: i64) -> i64 {
    near + i64::from((ms as u32).wrapping_sub(near as u32) as i32)
}

/// One tag and the size field after it.
pub fn read_tag(io: &mut impl Read) -> std::io::Result<Tag> {
    let mut head = [0u8; 11];
    io.read_exact(&mut head)?;
    let size = (usize::from(head[1]) << 16) | (usize::from(head[2]) << 8) | usize::from(head[3]);
    if size > MAX_TAG {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("a tag of {size} bytes")));
    }
    let ms = (u32::from(head[7]) << 24) | (u32::from(head[4]) << 16) | (u32::from(head[5]) << 8) | u32::from(head[6]);
    let mut body = vec![0u8; size + 4];
    io.read_exact(&mut body)?;
    body.truncate(size);
    let track = super::tracks::track_of(&head);
    let kind = match head[0] & 0x1f {
        8 => Kind::Audio,
        9 => Kind::Video,
        _ => Kind::Script,
    };
    Ok(Tag { kind, track, ms: i64::from(ms), body: Bytes::from(body) })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tag(kind: u8, ms: u32, body: &[u8]) -> Vec<u8> {
        let n = body.len();
        let mut out = vec![kind, (n >> 16) as u8, (n >> 8) as u8, n as u8, (ms >> 16) as u8, (ms >> 8) as u8, ms as u8, (ms >> 24) as u8, 0, 0, 0];
        out.extend_from_slice(body);
        out.extend_from_slice(&((n + 11) as u32).to_be_bytes());
        out
    }

    #[test]
    fn a_connection_goes_on_past_the_wrap_and_a_later_one_can_join_its_time() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let relay = listener.local_addr().unwrap();
        let serve = std::thread::spawn(move || {
            let mut sock = listener.accept().unwrap().0;
            sock.write_all(b"FLV\x01\x05\0\0\0\x09\0\0\0\0").unwrap();
            for ms in [u32::MAX - 39, 1, u32::MAX - 9, 41] {
                sock.write_all(&tag(9, ms, &[0x17, 1, 0, 0, 0, 9])).unwrap();
            }
            let _ = sock.read(&mut [0u8; 256]);
        });
        let wrap = 1i64 << 32;
        let mut r = Reader::open(relay, "live/main", Duration::from_secs(5)).unwrap();
        let first = r.next().unwrap();
        assert_eq!(first.ms, wrap - 40);
        assert_eq!(r.next().unwrap().ms, wrap + 1);
        let mut late = r.next().unwrap();
        assert_eq!(late.ms, wrap - 10, "sound a little behind the picture");
        r.align(&mut late, 3 * wrap + 100);
        assert_eq!(late.ms, 3 * wrap - 10);
        assert_eq!(r.next().unwrap().ms, 3 * wrap + 41);
        drop(r);
        serve.join().unwrap();
    }

    #[test]
    fn tags_read_back_with_their_kind_time_and_body() {
        let mut bytes = tag(9, 0x0100_0203, &[0x17, 1, 0, 0, 0, 9]);
        bytes.extend(tag(8, 40, &[0xaf, 1, 7]));
        let mut io = std::io::Cursor::new(bytes);
        let v = read_tag(&mut io).unwrap();
        assert_eq!((v.kind, v.ms, v.body.len()), (Kind::Video, 0x0100_0203, 6));
        let a = read_tag(&mut io).unwrap();
        assert_eq!((a.kind, a.track, a.ms, &a.body[..]), (Kind::Audio, 0, 40, &[0xaf, 1, 7][..]));
        assert_eq!(read_tag(&mut io).unwrap_err().kind(), std::io::ErrorKind::UnexpectedEof);
    }
}
