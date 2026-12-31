//! Protocol identity shared by every kit. Core names protocols; it does not import them.

/// Message integrations carry discrete units. Flow integrations carry timed media.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Family {
    Message,
    Flow,
}

impl Family {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Message => "message",
            Self::Flow => "flow",
        }
    }
}

/// Stack layer a protocol occupies. Matches the constitution layer list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Layer {
    Direction,
    Payload,
    Session,
    Trust,
    Discovery,
    Timing,
    Carriage,
    HostIo,
    Wire,
}

impl Layer {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Direction => "direction",
            Self::Payload => "payload",
            Self::Session => "session",
            Self::Trust => "trust",
            Self::Discovery => "discovery",
            Self::Timing => "timing",
            Self::Carriage => "carriage",
            Self::HostIo => "host_io",
            Self::Wire => "wire",
        }
    }
}

/// A protocol a kit or adapter reports on a classified failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Protocol {
    pub name: &'static str,
    pub family: Family,
    pub layer: Layer,
}

impl Protocol {
    pub const IOPP: Self = Self {
        name: "iopp",
        family: Family::Message,
        layer: Layer::Direction,
    };
    pub const JSON: Self = Self {
        name: "json",
        family: Family::Message,
        layer: Layer::Payload,
    };
    pub const HTTP: Self = Self {
        name: "http",
        family: Family::Message,
        layer: Layer::Session,
    };
    pub const TLS: Self = Self {
        name: "tls",
        family: Family::Message,
        layer: Layer::Trust,
    };
    pub const DNS: Self = Self {
        name: "dns",
        family: Family::Message,
        layer: Layer::Discovery,
    };
    pub const PCM: Self = Self {
        name: "pcm",
        family: Family::Flow,
        layer: Layer::Payload,
    };
    pub const ALAC: Self = Self {
        name: "alac",
        family: Family::Flow,
        layer: Layer::Payload,
    };
    pub const RTSP: Self = Self {
        name: "rtsp",
        family: Family::Flow,
        layer: Layer::Session,
    };
    pub const HAP: Self = Self {
        name: "hap",
        family: Family::Flow,
        layer: Layer::Trust,
    };
    pub const MDNS: Self = Self {
        name: "mdns",
        family: Family::Flow,
        layer: Layer::Discovery,
    };
    pub const NTP: Self = Self {
        name: "ntp",
        family: Family::Flow,
        layer: Layer::Timing,
    };
    pub const RTP: Self = Self {
        name: "rtp",
        family: Family::Flow,
        layer: Layer::Carriage,
    };
    pub const WASAPI: Self = Self {
        name: "wasapi",
        family: Family::Flow,
        layer: Layer::HostIo,
    };

    pub const ALL: [Self; 13] = [
        Self::IOPP,
        Self::JSON,
        Self::HTTP,
        Self::TLS,
        Self::DNS,
        Self::PCM,
        Self::ALAC,
        Self::RTSP,
        Self::HAP,
        Self::MDNS,
        Self::NTP,
        Self::RTP,
        Self::WASAPI,
    ];

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|protocol| protocol.name == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_protocols_keep_family_and_layer() {
        assert_eq!(Protocol::HTTP.family, Family::Message);
        assert_eq!(Protocol::HTTP.layer, Layer::Session);
        assert_eq!(Protocol::HAP.family, Family::Flow);
        assert_eq!(Protocol::HAP.layer, Layer::Trust);
        assert_eq!(Protocol::RTP.layer, Layer::Carriage);
        assert_eq!(Protocol::from_name("rtsp"), Some(Protocol::RTSP));
        assert_eq!(Protocol::from_name("airplay"), None);
    }
}
