//! Identify by contract: the Contract the Receive Location binds its content
//! to, which proves nothing.
//!
//! A binding is a statement about the content's shape, and anyone who can
//! produce the shape can produce the binding, so it names no Party: the
//! claim is the Contract's name, *detected*. Who the content is from is what
//! its sender proved (the owner, 2026-11-10: a Party only from what the
//! sender proved). Where a Contract is agreed with a Party, `identity_contract::authorize`
//! compares that Party with the one the sender proved and refuses another,
//! once (ADR-0019, amendment 2026-11-11; ADR-0050 section 5).
//!
//! A binding with no name is an error, not an absence.
//!
//! The interchange senders ADR-0050 lists beside this leaf — ISA06, UNB S002,
//! MSH-3 — are promoted by the EDI and HL7 content technologies and read by
//! `identity/stream` under their promoted names; this leaf reads the
//! binding, not the envelope.

use identity::identify::{IdentifyError, Presented, XmipStreamIdentifier};
use stream::BaseStream;
use xcore::Mechanism;

/// The mechanism this module implements, declared here.
///
/// The Contract the content is bound to where it arrives; it names no Party
/// (ADR-0019, amendment 2026-11-11). **Identifies. Does not authenticate.**
#[must_use]
pub fn mechanism() -> Mechanism {
    Mechanism::declare(
        env!("CARGO_PKG_NAME"),
        "contract",
        xcore::IdentityClass::SharedSecret,
        xcore::Layer::Message,
        xcore::Assurance::Identifies,
    )
}

/// Presents the Contract a Receive Location binds its content to.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Contract {
    name: String,
}

impl Contract {
    /// The Contract `name`, as the Receive Location names it.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}

impl XmipStreamIdentifier for Contract {
    fn mechanism(&self) -> Mechanism {
        mechanism()
    }

    fn identify(&self, _stream: &BaseStream) -> Result<Option<Presented>, IdentifyError> {
        if self.name.trim().is_empty() {
            return Err(IdentifyError::new(
                "the content is bound to a contract with no name",
            ));
        }
        Ok(Some(Presented::detected(self.mechanism(), &self.name)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use stream::XmipStream;
    use xcore::{Established, Layer, XmipStreamId};

    fn stream() -> XmipStream {
        XmipStream::new(XmipStreamId::new(3), b"<Order/>".to_vec(), None)
    }

    #[test]
    fn the_bound_contract_is_a_detected_claim_and_names_no_party() {
        let claim = Contract::new("party-x-orders-v2")
            .identify(&stream())
            .expect("the stream should be read")
            .expect("the stream should carry a claim");

        assert_eq!(claim.value, "party-x-orders-v2");
        assert_eq!(claim.established, Established::Detected);
        assert_eq!(claim.layer(), Layer::Message);
        assert_eq!(claim.mechanism.name(), "contract");
        assert!(claim.evidence.is_empty(), "{:?}", claim.evidence);
    }

    #[test]
    fn a_binding_without_a_name_is_an_error_and_not_an_absence() {
        let failure = Contract::new("  ")
            .identify(&stream())
            .expect_err("a binding without a name should be refused");

        assert!(failure.message.contains("no name"), "{failure}");
    }
}
