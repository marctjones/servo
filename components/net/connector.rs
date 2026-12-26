/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Certificate policy the embedder and tests still record.
//!
//! Page loads do not open HTTP or TLS inside Servo. The test embedder keeps a
//! client so local test servers can answer the network hook.

use std::collections::hash_map::HashMap;
use std::sync::Arc;

use parking_lot::Mutex;
use rustls_pki_types::{CertificateDer, ServerName};

#[derive(Clone, Debug, Default)]
struct CertificateErrorOverrideManagerInternal {
    /// A mapping of certificates and their hosts, which have seen certificate errors.
    certificates_failing_to_verify: HashMap<ServerName<'static>, CertificateDer<'static>>,
    /// A list of certificates that should be accepted despite encountering verification
    /// errors.
    overrides: Vec<CertificateDer<'static>>,
}

/// This data structure is used to track certificate verification errors and overrides.
#[derive(Clone, Debug, Default)]
pub struct CertificateErrorOverrideManager(Arc<Mutex<CertificateErrorOverrideManagerInternal>>);

impl CertificateErrorOverrideManager {
    pub fn new() -> Self {
        Self(Default::default())
    }

    /// Add a certificate to this manager's list of certificates for which to ignore
    /// validation errors.
    pub fn add_override(&self, certificate: &CertificateDer<'static>) {
        self.0.lock().overrides.push(certificate.clone());
    }
}

#[derive(Clone, Debug, Default)]
pub enum CACertificates<'de> {
    #[default]
    Default,
    Override(Vec<CertificateDer<'de>>),
}

#[cfg(feature = "test-util")]
mod test_tls {
    use std::sync::{Arc, LazyLock};

    use log::warn;
    use rustls::client::danger::ServerCertVerifier;
    use rustls::crypto::CryptoProvider;
    use rustls::ClientConfig;
    use rustls_pki_types::{CertificateDer, ServerName, UnixTime};
    use servo_config::pref;

    use super::{CACertificates, CertificateErrorOverrideManager};

    pub type TlsConfig = ClientConfig;

    /// Create a TLS config for the test embedder's HTTP client.
    pub fn create_tls_config(
        ca_certificates: CACertificates<'static>,
        ignore_certificate_errors: bool,
        override_manager: CertificateErrorOverrideManager,
    ) -> TlsConfig {
        let verifier = CertificateVerificationOverrideVerifier::new(
            ca_certificates,
            ignore_certificate_errors,
            override_manager,
        );
        rustls::ClientConfig::builder()
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(verifier))
            .with_no_client_auth()
    }

    static CRYPTO_PROVIDER_CACHE: LazyLock<Arc<CryptoProvider>> = LazyLock::new(|| {
        CryptoProvider::get_default()
            .cloned()
            .unwrap_or_else(|| {
                #[cfg(feature = "aws-lc-rs")]
                {
                    warn!(
                        "Default crypto provider not initialized before first access in connector."
                    );
                    Arc::new(rustls::crypto::aws_lc_rs::default_provider())
                }
                #[cfg(not(feature = "aws-lc-rs"))]
                {
                    panic!(
                        "Default crypto provider not initialized before first access in connector."
                    );
                }
            })
    });

    static RUSTLS_PLATFORM_VERIFIER_CACHE: LazyLock<Arc<rustls_platform_verifier::Verifier>> =
        LazyLock::new(|| {
            Arc::new(
                rustls_platform_verifier::Verifier::new(CRYPTO_PROVIDER_CACHE.clone())
                    .expect("Could not initialize platform certificate verifier"),
            )
        });

    #[derive(Debug)]
    struct CertificateVerificationOverrideVerifier {
        main_verifier: Arc<dyn ServerCertVerifier>,
        ignore_certificate_errors: bool,
        override_manager: CertificateErrorOverrideManager,
    }

    impl CertificateVerificationOverrideVerifier {
        fn new(
            ca_certficates: CACertificates<'static>,
            ignore_certificate_errors: bool,
            override_manager: CertificateErrorOverrideManager,
        ) -> Self {
            let use_webpki_roots = cfg!(target_os = "android") || pref!(network_use_webpki_roots);
            let main_verifier = if !use_webpki_roots {
                let verifier = match ca_certficates {
                    CACertificates::Default => RUSTLS_PLATFORM_VERIFIER_CACHE.clone(),
                    CACertificates::Override(_certificates) => {
                        #[cfg(target_os = "android")]
                        unreachable!("Android should always use the WebPKI verifier.");
                        #[cfg(not(target_os = "android"))]
                        {
                            let verifier = rustls_platform_verifier::Verifier::new_with_extra_roots(
                                _certificates,
                                CRYPTO_PROVIDER_CACHE.clone(),
                            )
                            .expect("Could not initialize platform certificate verifier");
                            Arc::new(verifier)
                        }
                    },
                };
                verifier as Arc<dyn ServerCertVerifier>
            } else {
                let mut root_store =
                    rustls::RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
                match ca_certficates {
                    CACertificates::Default => {},
                    CACertificates::Override(certificates) => {
                        for certificate in certificates {
                            if root_store.add(certificate).is_err() {
                                log::error!("Could not add an override certificate.");
                            }
                        }
                    },
                }
                rustls::client::WebPkiServerVerifier::builder(root_store.into())
                    .build()
                    .expect("Could not initialize platform certificate verifier.")
                    as Arc<dyn ServerCertVerifier>
            };

            Self {
                main_verifier,
                ignore_certificate_errors,
                override_manager,
            }
        }
    }

    impl rustls::client::danger::ServerCertVerifier for CertificateVerificationOverrideVerifier {
        fn verify_tls12_signature(
            &self,
            message: &[u8],
            cert: &CertificateDer<'_>,
            dss: &rustls::DigitallySignedStruct,
        ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
            self.main_verifier
                .verify_tls12_signature(message, cert, dss)
        }

        fn verify_tls13_signature(
            &self,
            message: &[u8],
            cert: &CertificateDer<'_>,
            dss: &rustls::DigitallySignedStruct,
        ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
            self.main_verifier
                .verify_tls13_signature(message, cert, dss)
        }

        fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> {
            self.main_verifier.supported_verify_schemes()
        }

        fn verify_server_cert(
            &self,
            end_entity: &CertificateDer<'_>,
            intermediates: &[CertificateDer<'_>],
            server_name: &ServerName<'_>,
            ocsp_response: &[u8],
            now: UnixTime,
        ) -> Result<rustls::client::danger::ServerCertVerified, rustls::Error> {
            let error = match self.main_verifier.verify_server_cert(
                end_entity,
                intermediates,
                server_name,
                ocsp_response,
                now,
            ) {
                Ok(result) => return Ok(result),
                Err(error) => error,
            };

            if self.ignore_certificate_errors {
                warn!("Ignoring certficate error: {error:?}");
                return Ok(rustls::client::danger::ServerCertVerified::assertion());
            }

            for cert_with_exception in &*self.override_manager.0.lock().overrides {
                if *end_entity == *cert_with_exception {
                    return Ok(rustls::client::danger::ServerCertVerified::assertion());
                }
            }
            self.override_manager
                .0
                .lock()
                .certificates_failing_to_verify
                .insert(server_name.to_owned(), end_entity.clone().into_owned());
            Err(error)
        }
    }
}

#[cfg(feature = "test-util")]
pub use test_tls::{TlsConfig, create_tls_config};
