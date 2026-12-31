# mdns

mDNS **location** contracts: browse and advertise. Service **discovery** stays in the product. The `mdns-sd` crate lives in the product adapter. Historical spec slug: network (**031**).

`BrowseDeadline` is the concrete browse window over `kernel::Deadline`. Failures use `MdnsError`. A browse that stops or whose window ends with no peers is `MdnsError::Timeout`.
