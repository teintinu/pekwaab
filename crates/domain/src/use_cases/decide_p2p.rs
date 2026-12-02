//! Decides whether a client should join the peer swarm for a given network and consent state.
//!
//! P2P is opportunistic: when the network is slow, metered or roaming the client keeps using the
//! backend instead of spending uplink, battery and data on WebRTC.

use crate::DomainError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NetworkClass {
    Wifi,
    Cellular5g,
    Cellular4g,
    Cellular3g,
    Cellular2g,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct P2pContext {
    pub consent: bool,
    pub network: NetworkClass,
    pub save_data: bool,
    pub roaming: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum P2pDisabledReason {
    NoConsent,
    SlowNetwork,
    DataSaving,
    Roaming,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum P2pDecision {
    Direct,
    Disabled(P2pDisabledReason),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct DecideP2p;

impl DecideP2p {
    pub fn execute(&self, context: P2pContext) -> Result<P2pDecision, DomainError> {
        if !context.consent {
            return Ok(P2pDecision::Disabled(P2pDisabledReason::NoConsent));
        }
        if context.roaming {
            return Ok(P2pDecision::Disabled(P2pDisabledReason::Roaming));
        }
        if context.save_data {
            return Ok(P2pDecision::Disabled(P2pDisabledReason::DataSaving));
        }
        if matches!(
            context.network,
            NetworkClass::Cellular2g | NetworkClass::Cellular3g | NetworkClass::Unknown
        ) {
            return Ok(P2pDecision::Disabled(P2pDisabledReason::SlowNetwork));
        }
        Ok(P2pDecision::Direct)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context(network: NetworkClass) -> P2pContext {
        P2pContext {
            consent: true,
            network,
            save_data: false,
            roaming: false,
        }
    }

    #[test]
    fn allows_direct_p2p_on_wifi_and_fast_cellular() {
        for network in [
            NetworkClass::Wifi,
            NetworkClass::Cellular5g,
            NetworkClass::Cellular4g,
        ] {
            assert_eq!(
                DecideP2p.execute(context(network)).unwrap(),
                P2pDecision::Direct
            );
        }
    }

    #[test]
    fn keeps_3g_and_2g_on_the_backend() {
        for network in [NetworkClass::Cellular3g, NetworkClass::Cellular2g] {
            assert_eq!(
                DecideP2p.execute(context(network)).unwrap(),
                P2pDecision::Disabled(P2pDisabledReason::SlowNetwork)
            );
        }
    }

    #[test]
    fn respects_consent_data_saving_and_roaming() {
        let mut disabled = context(NetworkClass::Wifi);
        disabled.consent = false;
        assert_eq!(
            DecideP2p.execute(disabled).unwrap(),
            P2pDecision::Disabled(P2pDisabledReason::NoConsent)
        );
        let mut saving = context(NetworkClass::Wifi);
        saving.save_data = true;
        assert_eq!(
            DecideP2p.execute(saving).unwrap(),
            P2pDecision::Disabled(P2pDisabledReason::DataSaving)
        );
        let mut roaming = context(NetworkClass::Wifi);
        roaming.roaming = true;
        assert_eq!(
            DecideP2p.execute(roaming).unwrap(),
            P2pDecision::Disabled(P2pDisabledReason::Roaming)
        );
    }

    #[test]
    fn unknown_networks_are_treated_conservatively() {
        // Unknown speed still uses the backend because the client cannot prove it is cheap.
        assert_eq!(
            DecideP2p.execute(context(NetworkClass::Unknown)).unwrap(),
            P2pDecision::Disabled(P2pDisabledReason::SlowNetwork)
        );
    }
}
