//! A connection's reads bounded by a timeout, a TCP connection's and a Unix
//! domain socket's alike, and what a peer that has already hung up means
//! for it.
//!
//! **A connection whose peer has hung up keeps no read waiting.** What the
//! peer sent before it closed is still there, and the reads return it and
//! then its end at once. macOS refuses every option on such a socket
//! (`EINVAL`, which POSIX allows for a socket that has been shut down), and
//! a Unix domain socket whose sender wrote and closed before the accept is
//! one: its Stream was lost there, every time (open problem 273). Linux and
//! Windows set the option all the same. So a refusal where the system says
//! the peer has hung up is no failure; any other refusal is.

use std::io;
use std::net::TcpStream;
use std::time::Duration;

use crate::error::{Result, classify};

/// A connection whose reads a timeout bounds: a TCP connection, or a Unix
/// domain socket's, as [`settle`] takes either.
pub trait Connection: rustix::fd::AsFd {
    /// Bound each read by `within`, as the standard library sets it.
    ///
    /// # Errors
    /// Where the operating system refused the option.
    fn bound_reads(&self, within: Duration) -> io::Result<()>;
}

impl Connection for TcpStream {
    fn bound_reads(&self, within: Duration) -> io::Result<()> {
        self.set_read_timeout(Some(within))
    }
}

#[cfg(unix)]
impl Connection for std::os::unix::net::UnixStream {
    fn bound_reads(&self, within: Duration) -> io::Result<()> {
        self.set_read_timeout(Some(within))
    }
}

/// Apply `timeout` to a connection's reads; `None` waits forever. A peer
/// that has already hung up leaves nothing to wait for, so the system's
/// refusal then is no failure.
///
/// # Errors
/// Where the socket refused the option and its peer is still there.
pub fn settle(stream: &impl Connection, timeout: Option<Duration>) -> Result<()> {
    let Some(timeout) = timeout else {
        return Ok(());
    };
    match stream.bound_reads(timeout) {
        Err(refused) if !hung_up(stream) => Err(classify("setting the read timeout", &refused)),
        _ => Ok(()),
    }
}

/// Whether the system says `stream`'s peer has hung up, asked without
/// waiting.
fn hung_up(stream: &impl rustix::fd::AsFd) -> bool {
    use rustix::event::{PollFd, PollFlags, Timespec, poll};

    let mut polled = [PollFd::new(stream, PollFlags::IN)];
    // A zero wait: the answer is what the system knows now.
    poll(&mut polled, Some(&Timespec::default())).is_ok()
        && polled[0].revents().contains(PollFlags::HUP)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn a_connection_whose_peer_wrote_and_hung_up_settles_and_reads_whole() {
        use std::io::{Read, Write};
        use std::os::unix::net::UnixStream;

        // The sender writes and closes before its peer is settled: macOS
        // refuses the timeout on the end left, as on one accepted after its
        // sender closed, and the Stream was lost. A pair needs no path.
        let (mut sender, mut left) = UnixStream::pair().expect("paired");
        sender.write_all(b"an order").expect("written");
        drop(sender);

        settle(&left, Some(Duration::from_secs(2))).expect("settled");
        let mut read = Vec::new();
        left.read_to_end(&mut read).expect("read to its end");

        assert_eq!(read, b"an order");
    }

    #[test]
    fn a_connection_whose_peer_is_there_is_bounded_as_asked() {
        let (listener, address) = super::super::bind_tcp("127.0.0.1:0").expect("bound");
        let _peer = TcpStream::connect(address).expect("connected");
        let (accepted, _) = listener.accept().expect("accepted");

        settle(&accepted, Some(Duration::from_secs(2))).expect("settled");

        assert_eq!(
            accepted.read_timeout().expect("its timeout"),
            Some(Duration::from_secs(2))
        );
        assert!(!hung_up(&accepted), "the peer is there");
    }
}
