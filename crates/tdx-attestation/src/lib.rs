//! Note, defaults to tsm only attestation through

use async_trait::async_trait;
pub use dstack_core::InnerAttestationHelper;
use sha2::{Digest, Sha256};

pub struct Attestation {}

impl Attestation {
    pub fn new() -> Self {
        Self {}
    }
}

#[cfg(all(feature = "tsm_only", feature = "full_c_driver"))]
compile_error!("select only one TDX attestation driver");

#[cfg(any(feature = "tsm_only", feature = "full_c_driver"))]
#[async_trait]
impl InnerAttestationHelper for Attestation {
    type Appdata = Vec<u8>;
    type Quote = String;
    type VerificationResult = dcap_qvl::verify::VerifiedReport;

    async fn get_quote(&self, appdata: Self::Appdata) -> anyhow::Result<Self::Quote> {
        let preimage = format!("register{}", hex::encode(appdata));
        let mut hasher = Sha256::new();
        hasher.update(preimage);
        let hashed = hasher.finalize();
        let mut padded_report_data = [0_u8; 64];
        padded_report_data[..hashed.len()].copy_from_slice(&hashed);

        #[cfg(feature = "tsm_only")]
        let quote = {
            use tsm_client::{make_client, report};

            let client = make_client()?;
            let request = report::Request {
                in_blob: padded_report_data.to_vec(),
                privilege: None,
                get_aux_blob: false,
            };
            let mut report = report::create(client, request)?;
            report.get()?.out_blob
        };

        #[cfg(feature = "full_c_driver")]
        let (_, quote) = tdx_attest::get_quote(&padded_report_data, None)?;
        let hex_quote = hex::encode(quote);
        #[cfg(feature = "full_c_driver")]
        println!("Hex Output: {}", hex_quote);
        Ok(hex_quote)
    }

    async fn verify_quote(&self, quote: Self::Quote) -> anyhow::Result<Self::VerificationResult> {
        use dcap_qvl::collateral::{CollateralClient, INTEL_PCS_URL};

        CollateralClient::with_default_http(INTEL_PCS_URL)?
            .fetch_and_verify(&hex::decode(quote)?)
            .await
    }
}
