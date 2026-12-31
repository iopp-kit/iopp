# ntp

NTP timing contracts: clock and follower. The host clock adapter lives in the product. Failures use `NtpError`.

`FollowDeadline` is the concrete NTP follow poll window over `kernel::Deadline`. The default budget is 50ms.
