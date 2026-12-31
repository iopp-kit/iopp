//! Route dispatch for [`Incoming`] and [`Admit`] operations (HTTP/Django adapters).

use super::operation::traits::{Admit, Incoming, Serve, StatusReport};

/// Find push-in ingest operation by [`Incoming::route`].
pub fn resolve_incoming<'a, I: Incoming>(
    route: &str,
    table: &'a [(&'static str, I)],
) -> Option<&'a I> {
    table
        .iter()
        .find(|(pattern, op)| *pattern == route || op.route() == route)
        .map(|(_, op)| op)
}

/// Find pull-out serve operation by [`Serve::route`].
pub fn resolve_serve<'a, S: Serve>(route: &str, table: &'a [(&'static str, S)]) -> Option<&'a S> {
    table
        .iter()
        .find(|(pattern, op)| *pattern == route || op.route() == route)
        .map(|(_, op)| op)
}

/// Find push-in status report operation by [`StatusReport::route`].
pub fn resolve_status_report<'a, R: StatusReport>(
    route: &str,
    table: &'a [(&'static str, R)],
) -> Option<&'a R> {
    table
        .iter()
        .find(|(pattern, op)| *pattern == route || op.route() == route)
        .map(|(_, op)| op)
}

/// Find admit operation by [`Admit::route`].
pub fn resolve_admit<'a, A: Admit>(route: &str, table: &'a [(&'static str, A)]) -> Option<&'a A> {
    table
        .iter()
        .find(|(pattern, op)| *pattern == route || op.route() == route)
        .map(|(_, op)| op)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integration::client::ClientError;

    struct RouteIncoming(&'static str);

    impl Incoming for RouteIncoming {
        fn route(&self) -> &'static str {
            self.0
        }

        fn verify(&self, _: &[u8], _: &[(&str, &str)]) -> Result<String, ClientError> {
            Ok("id".into())
        }

        fn parse(&self, body: &[u8]) -> Result<Vec<u8>, ClientError> {
            Ok(body.to_vec())
        }
    }

    struct RouteServe;

    impl Serve for RouteServe {
        fn route(&self) -> &'static str {
            "/serve/x"
        }

        fn authorize(&self, _: &[u8], _: &[(&str, &str)]) -> Result<(), ClientError> {
            Ok(())
        }

        fn overlap(&self) -> u64 {
            0
        }

        fn decode_cursor(&self, _: &[u8], _: &[(&str, &str)]) -> Result<Option<u64>, ClientError> {
            Ok(None)
        }

        fn position(&self, _: &[u8]) -> u64 {
            0
        }

        fn build_page(&self, _: &[Vec<u8>], _: Option<u64>) -> Result<Vec<u8>, ClientError> {
            Ok(vec![])
        }
    }

    #[test]
    fn resolve_serve_by_hook_route() {
        let table = [("ignored", RouteServe)];
        assert!(resolve_serve("/serve/x", &table).is_some());
        assert!(resolve_serve("/other", &table).is_none());
    }

    #[test]
    fn resolve_incoming_by_hook_route() {
        let table = [("ignored", RouteIncoming("/hooks/x"))];
        assert!(resolve_incoming("/hooks/x", &table).is_some());
        assert!(resolve_incoming("/other", &table).is_none());
    }

    struct RouteStatusReport;

    impl StatusReport for RouteStatusReport {
        fn route(&self) -> &'static str {
            "/hooks/status"
        }

        fn verify(&self, _: &[u8], _: &[(&str, &str)]) -> Result<String, ClientError> {
            Ok("id".into())
        }

        fn parse(&self, body: &[u8]) -> Result<Vec<u8>, ClientError> {
            Ok(body.to_vec())
        }
    }

    #[test]
    fn resolve_status_report_by_hook_route() {
        let table = [("ignored", RouteStatusReport)];
        assert!(resolve_status_report("/hooks/status", &table).is_some());
        assert!(resolve_status_report("/other", &table).is_none());
    }
}