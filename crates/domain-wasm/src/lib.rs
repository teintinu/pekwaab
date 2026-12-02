//! WASM bindings for the Pekwaab domain.
//!
//! The browser must use the same rules as the backend, especially offline where no API call is
//! possible. These exports are thin JSON adapters over `pekwaab-domain`; no rule lives here.

use pekwaab_domain::entities::{Bookmark, GeoPoint, Hazard, OfflineAsset, VehicleProfile};
use pekwaab_domain::use_cases::{
    DecideP2p, DrivingContext, EstimateEnergy, EvaluateHazardAlerts, NetworkClass, P2pContext,
    PlanOfflineCoverage, PlanOfflineRemoval,
};
use wasm_bindgen::prelude::*;

fn js_error(error: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&error.to_string())
}

#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Estimates energy for a JSON `VehicleProfile` and a JSON array of `GeoPoint`.
#[wasm_bindgen]
pub fn estimate_energy(vehicle_json: &str, points_json: &str) -> Result<String, JsValue> {
    let vehicle: VehicleProfile = serde_json::from_str(vehicle_json).map_err(js_error)?;
    let points: Vec<GeoPoint> = serde_json::from_str(points_json).map_err(js_error)?;
    let estimate = EstimateEnergy
        .execute(&vehicle, &points)
        .map_err(js_error)?;
    serde_json::to_string(&estimate).map_err(js_error)
}

/// Offline coverage for a JSON array of `GeoPoint`, padded by `corridor_km`.
#[wasm_bindgen]
pub fn offline_coverage(points_json: &str, corridor_km: f64) -> Result<String, JsValue> {
    let points: Vec<GeoPoint> = serde_json::from_str(points_json).map_err(js_error)?;
    let coverage = PlanOfflineCoverage
        .execute(&points, corridor_km)
        .map_err(js_error)?;
    serde_json::to_string(&coverage).map_err(js_error)
}

/// Maximum automatic upload attempts for an offline report.
#[wasm_bindgen]
pub fn max_upload_attempts() -> u32 {
    pekwaab_domain::use_cases::MAX_UPLOAD_ATTEMPTS
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_the_workspace_version() {
        assert_eq!(super::version(), "0.0.1");
    }
}

/// Plans deleting one offline asset and every asset that depends on it.
#[wasm_bindgen]
pub fn plan_offline_removal(assets_json: &str, target_id: &str) -> Result<String, JsValue> {
    let assets: Vec<OfflineAsset> = serde_json::from_str(assets_json).map_err(js_error)?;
    let plan = PlanOfflineRemoval
        .execute(&assets, target_id)
        .map_err(js_error)?;
    serde_json::to_string(&plan).map_err(js_error)
}

/// Filters hazards to the ones ahead of the driver.
#[wasm_bindgen]
pub fn evaluate_hazard_alerts(
    context_json: &str,
    now_ms: f64,
    hazards_json: &str,
    lookahead_m: f64,
) -> Result<String, JsValue> {
    let context: DrivingContext = serde_json::from_str(context_json).map_err(js_error)?;
    let hazards: Vec<Hazard> = serde_json::from_str(hazards_json).map_err(js_error)?;
    let alerts = EvaluateHazardAlerts
        .execute(context, now_ms as u64, &hazards, lookahead_m)
        .map_err(js_error)?;
    serde_json::to_string(&alerts).map_err(js_error)
}

/// Validates a bookmark payload before the web client stores or syncs it.
#[wasm_bindgen]
pub fn validate_bookmark(json: &str) -> Result<bool, JsValue> {
    let bookmark: Bookmark = serde_json::from_str(json).map_err(js_error)?;
    bookmark.validate().map_err(js_error)?;
    Ok(true)
}

/// Decides whether the browser may join the peer swarm on this network.
#[wasm_bindgen]
pub fn decide_p2p(
    consent: bool,
    network: &str,
    save_data: bool,
    roaming: bool,
) -> Result<String, JsValue> {
    let network = match network {
        "wifi" => NetworkClass::Wifi,
        "5g" => NetworkClass::Cellular5g,
        "4g" => NetworkClass::Cellular4g,
        "3g" => NetworkClass::Cellular3g,
        "2g" => NetworkClass::Cellular2g,
        _ => NetworkClass::Unknown,
    };
    let decision = DecideP2p
        .execute(P2pContext {
            consent,
            network,
            save_data,
            roaming,
        })
        .map_err(js_error)?;
    match decision {
        pekwaab_domain::use_cases::P2pDecision::Direct => Ok("direct".into()),
        pekwaab_domain::use_cases::P2pDecision::Disabled(reason) => {
            Ok(format!("disabled:{reason:?}"))
        }
    }
}
