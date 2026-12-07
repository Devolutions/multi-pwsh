use std::sync::Arc;
use std::time::Duration;

use rustls::crypto::aws_lc_rs;
use ureq::tls::{RootCerts, TlsConfig};
use ureq::Agent;

pub(crate) fn new_agent() -> Agent {
    new_agent_with_timeouts(None, None)
}

pub(crate) fn new_agent_with_timeouts(connect_timeout: Option<Duration>, read_timeout: Option<Duration>) -> Agent {
    let tls_config = TlsConfig::builder()
        .root_certs(RootCerts::PlatformVerifier)
        .unversioned_rustls_crypto_provider(Arc::new(aws_lc_rs::default_provider()))
        .build();

    Agent::config_builder()
        .tls_config(tls_config)
        .timeout_connect(connect_timeout)
        .timeout_per_read(read_timeout)
        .build()
        .new_agent()
}
