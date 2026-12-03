use rustls::crypto::{aws_lc_rs, CryptoProvider};
use rustls::{ClientConfig, RootCertStore};
use std::sync::Arc;

pub(crate) fn post_quantum_config() -> Option<ClientConfig> {
    if CryptoProvider::get_default().is_some() {
        return None;
    }
    let roots = RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    let mut config = ClientConfig::builder_with_provider(Arc::new(aws_lc_rs::default_provider()))
        .with_safe_default_protocol_versions()
        .ok()?
        .with_root_certificates(roots)
        .with_no_client_auth();
    config.alpn_protocols = vec![b"http/1.1".to_vec()];
    Some(config)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustls::NamedGroup;

    #[test]
    fn leads_with_ml_kem_and_defers_to_an_installed_provider() {
        let config = post_quantum_config().expect("no provider is installed yet");
        assert_eq!(
            config.crypto_provider().kx_groups[0].name(),
            NamedGroup::X25519MLKEM768
        );

        rustls::crypto::ring::default_provider()
            .install_default()
            .expect("first install");
        assert!(post_quantum_config().is_none());
    }
}
