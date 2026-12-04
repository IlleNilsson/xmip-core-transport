//! What carries a technology's bytes over IP: TCP's stream or UDP's
//! datagrams. What a Receive Location listens over is said by its
//! technology ([`crate::Transport::listens_over`]), so an environment opens
//! its firewall for the protocol the Location listens on, and the System
//! Tests publish a container's port as it is listened on (ADR-0015,
//! amendment 2026-12-05).
//!
//! Until 2026-12-05 DNS and syslog each declared this enum for themselves,
//! and `xmip-service --listening` said every port TCP, a UDP Location's
//! too (open problem 173).

/// TCP or UDP.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Carrier {
    /// UDP's datagrams.
    Udp,
    /// TCP's stream.
    Tcp,
}

impl Carrier {
    /// The protocol's name as a firewall and a container tool write it
    /// after a port: `tcp` or `udp`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Udp => "udp",
            Self::Tcp => "tcp",
        }
    }
}

impl core::fmt::Display for Carrier {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_carrier_is_written_as_a_firewall_writes_it() {
        assert_eq!(Carrier::Tcp.as_str(), "tcp");
        assert_eq!(Carrier::Udp.to_string(), "udp");
        assert_ne!(Carrier::Tcp, Carrier::Udp);
    }
}
