//! HTTPS clients with post-quantum key exchange.
//!
//! reqwest is built without a crypto provider of its own, so creating a client
//! before one is installed panics. Every client therefore starts here.

use std::sync::Once;

/// A `reqwest` client builder that uses rustls with aws-lc-rs.
///
/// X25519MLKEM768 is offered first. Servers without it use a classic group.
pub fn client_builder() -> reqwest::ClientBuilder {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(|| {
        // An error only means that a provider is already installed.
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    });
    reqwest::Client::builder()
}

/// [`client_builder`] with the default settings, like `reqwest::Client::new`.
pub fn client() -> reqwest::Client {
    client_builder().build().expect("reqwest client")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_post_quantum_key_exchange() {
        let _ = client();
        let provider = rustls::crypto::CryptoProvider::get_default().expect("installed provider");
        let groups: Vec<_> = provider.kx_groups.iter().map(|g| g.name()).collect();
        assert_eq!(
            groups.first(),
            Some(&rustls::NamedGroup::X25519MLKEM768),
            "{groups:?}"
        );
        assert!(
            groups.contains(&rustls::NamedGroup::X25519),
            "classic fallback missing: {groups:?}"
        );
    }
}
