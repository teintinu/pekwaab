use crate::use_cases::EnergyPrice;
use crate::DomainError;

pub trait EnergyPriceProvider: Send + Sync {
    fn prices(
        &self,
        region: &str,
        point: Option<(f64, f64)>,
    ) -> Result<Vec<EnergyPrice>, DomainError>;
}

pub struct NoEnergyPrices;

impl EnergyPriceProvider for NoEnergyPrices {
    fn prices(
        &self,
        _region: &str,
        _point: Option<(f64, f64)>,
    ) -> Result<Vec<EnergyPrice>, DomainError> {
        Ok(Vec::new())
    }
}
