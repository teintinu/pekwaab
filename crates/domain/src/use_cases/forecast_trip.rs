//! Pre-trip forecast: distance, time, energy per source and approximate cost.
use crate::entities::{EnergySource, VehicleKind, VehicleProfile};
use crate::DomainError;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EnergyPrice {
    pub source: EnergySource,
    pub price_per_unit: f64,
    pub currency: String,
    pub origin: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ForecastEnergy {
    pub source: EnergySource,
    pub quantity: Option<f64>,
    pub unit: String,
    pub unit_price: Option<f64>,
    pub currency: Option<String>,
    pub cost_cents: Option<u64>,
    pub price_source: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TripForecast {
    pub distance_m: f64,
    pub duration_s: f64,
    pub energy: Vec<ForecastEnergy>,
    pub total_cost_cents: Option<u64>,
    pub currency: Option<String>,
    pub unknown: Vec<EnergySource>,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ForecastTrip;

impl ForecastTrip {
    pub fn execute(
        &self,
        vehicle: &VehicleProfile,
        distance_m: f64,
        duration_s: f64,
        prices: &[EnergyPrice],
    ) -> Result<TripForecast, DomainError> {
        vehicle.validate()?;
        if !distance_m.is_finite()
            || distance_m <= 0.0
            || !duration_s.is_finite()
            || duration_s < 0.0
        {
            return Err(DomainError::Validation(
                "distance and duration must be valid".into(),
            ));
        }
        let sources = if vehicle.energy_sources.is_empty() {
            match vehicle.kind {
                VehicleKind::Electric => vec![EnergySource::Electric],
                VehicleKind::Combustion | VehicleKind::Hybrid => vec![EnergySource::Gasoline],
            }
        } else {
            vehicle.energy_sources.clone()
        };
        let mut energy = Vec::new();
        let mut unknown = Vec::new();
        let mut total = 0u64;
        let mut currency: Option<String> = None;
        let mut all_known = true;
        for source in sources {
            let consumption = vehicle
                .consumption_per_source
                .iter()
                .find(|item| item.source == source)
                .map(|item| item.value_per_100km)
                .or_else(|| match source {
                    EnergySource::Electric => vehicle
                        .reference_consumption_wh_per_km
                        .map(|wh_per_km| wh_per_km * 0.1),
                    _ => vehicle.fuel_l_per_100km,
                });
            let unit = match source {
                EnergySource::Electric => "kwh",
                EnergySource::Cng => "kg",
                _ => "l",
            };
            let price = prices.iter().find(|price| price.source == source);
            let quantity = consumption.map(|value| value * distance_m / 100_000.0);
            let line_currency = price.map(|price| price.currency.clone());
            if currency.is_none() {
                currency = line_currency.clone();
            }
            let cost = match (quantity, price) {
                (Some(quantity), Some(price)) if price.price_per_unit > 0.0 => {
                    let cents = (quantity * price.price_per_unit * 100.0).round();
                    if cents.is_finite() && cents >= 0.0 {
                        total += cents as u64;
                        Some(cents as u64)
                    } else {
                        all_known = false;
                        None
                    }
                }
                _ => {
                    all_known = false;
                    unknown.push(source);
                    None
                }
            };
            if let (Some(first), Some(other)) = (currency.as_ref(), line_currency.as_ref()) {
                if first != other {
                    all_known = false;
                }
            }
            energy.push(ForecastEnergy {
                source,
                quantity,
                unit: unit.into(),
                unit_price: price.map(|price| price.price_per_unit),
                currency: line_currency,
                cost_cents: cost,
                price_source: price
                    .map(|price| price.origin.clone())
                    .unwrap_or_else(|| "unknown".into()),
            });
        }
        Ok(TripForecast {
            distance_m,
            duration_s,
            energy,
            total_cost_cents: if all_known { Some(total) } else { None },
            currency,
            unknown,
        })
    }
}
